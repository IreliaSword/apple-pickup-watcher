//! Desktop task gate. Opening a SKU entry is not a purchase success.
use apw_core::catalog::Catalog;
use apw_core::config::Settings;
use apw_core::model::Target;
use apw_core::purchase::{self, CheckoutMode, PurchasePreferences, PurchaseProduct};
use apw_core::watcher::Event;
use serde::Serialize;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

pub const EVENT: &str = "watcher://purchase-assistant";

#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub phase: String,
    pub message: String,
    pub target: Option<Target>,
    pub active_mode: Option<CheckoutMode>,
    pub preferences: PurchasePreferences,
    pub products: Vec<PurchaseProduct>,
}

#[derive(Default)]
struct Gate {
    pending: HashMap<String, Option<u64>>,
    preferences: PurchasePreferences,
    running: bool,
    opened: bool,
    opening: bool,
    generation: u64,
    message: String,
    target: Option<Target>,
    active_mode: Option<CheckoutMode>,
}

pub struct Job {
    generation: u64,
    mode: CheckoutMode,
    url: String,
}

#[derive(Clone)]
pub struct Service {
    gate: Arc<Mutex<Gate>>,
    root: Result<PathBuf, String>,
}

impl Service {
    pub fn new(root: Result<PathBuf, String>, preferences: PurchasePreferences) -> Self {
        Self {
            gate: Arc::new(Mutex::new(Gate {
                preferences,
                ..Default::default()
            })),
            root,
        }
    }

    pub fn configure(&self, preferences: &PurchasePreferences) {
        let mut gate = self.gate.lock().unwrap_or_else(|e| e.into_inner());
        if gate.preferences.enabled != preferences.enabled
            || gate.preferences.checkout_mode != preferences.checkout_mode
        {
            gate.pending.clear();
            gate.generation += 1;
            gate.opening = false;
            if !gate.opened {
                gate.message.clear();
                gate.target = None;
                gate.active_mode = None;
            }
        }
        gate.preferences = preferences.clone();
    }

    pub fn status(&self, settings: &Settings, catalog: &Catalog) -> Status {
        let gate = self.gate.lock().unwrap_or_else(|e| e.into_inner());
        let phase = if !settings.purchase_assistant.enabled {
            "disabled"
        } else if gate.opening {
            "opening"
        } else if gate.opened {
            "opened"
        } else if !gate.message.is_empty() {
            "error"
        } else {
            "waiting"
        };
        let message = if !settings.purchase_assistant.enabled {
            "助手已停止；不会关闭已打开的 Chrome。"
        } else if gate.opened {
            "本次启动已请求打开一个 SKU 入口，后续到货不会打断页面。尚未加购、选择门店或下单。"
        } else if gate.opening {
            "正在启动专用 Chrome；不经过应用代理池。"
        } else if !gate.message.is_empty() {
            &gate.message
        } else {
            "等待新到货；按同轮候选优先级选择。账号登录状态需要你在专用窗口确认。"
        };
        Status {
            phase: phase.into(),
            message: message.into(),
            target: gate.target.clone(),
            active_mode: gate.active_mode,
            preferences: settings.purchase_assistant.clone(),
            products: purchase::products(&settings.targets, catalog, &settings.purchase_assistant),
        }
    }

    pub fn on_event(&self, event: &Event, settings: &Settings, catalog: &Catalog) -> Option<Job> {
        let mut gate = self.gate.lock().unwrap_or_else(|e| e.into_inner());
        match event {
            Event::RunStateChanged { running } => {
                gate.running = *running;
                gate.pending.clear();
                if !running {
                    gate.generation += 1;
                    gate.opening = false;
                    if !gate.opened {
                        gate.target = None;
                        gate.active_mode = None;
                    }
                }
            }
            Event::InStock { state }
                if gate.running
                    && gate.preferences.enabled
                    && settings.purchase_assistant == gate.preferences
                    && !gate.opened
                    && !gate.opening =>
            {
                gate.pending
                    .insert(state.target.key().0, state.last_checked_ms);
            }
            Event::CycleComplete { snapshot, .. } => {
                let selected = if gate.running
                    && gate.preferences.enabled
                    && settings.purchase_assistant == gate.preferences
                    && !gate.opened
                    && !gate.opening
                {
                    purchase::choose(
                        &gate.pending,
                        snapshot,
                        &settings.targets,
                        catalog,
                        &settings.purchase_assistant,
                    )
                } else {
                    None
                };
                gate.pending.clear();
                if let Some(target) = selected {
                    match purchase::product_url(&target, catalog) {
                        Ok(url) => {
                            gate.generation += 1;
                            gate.opening = true;
                            gate.message.clear();
                            gate.target = Some(target);
                            gate.active_mode = Some(settings.purchase_assistant.checkout_mode);
                            return Some(Job {
                                generation: gate.generation,
                                mode: settings.purchase_assistant.checkout_mode,
                                url,
                            });
                        }
                        Err(message) => gate.message = message,
                    }
                }
            }
            _ => {}
        }
        None
    }

    /// Called on a blocking worker, never in the inventory/notification pump.
    pub fn run(&self, job: Job) {
        self.run_with(job, |mode, url| {
            let root = self.root.as_ref().map_err(Clone::clone)?;
            super::purchase_browser::open(root, mode, url)
        });
    }

    fn run_with(&self, job: Job, open: impl FnOnce(CheckoutMode, &str) -> Result<(), String>) {
        let mut gate = self.gate.lock().unwrap_or_else(|e| e.into_inner());
        if gate.generation != job.generation || !gate.opening {
            return;
        }
        gate.opening = false;
        if !gate.preferences.enabled || job.mode != gate.preferences.checkout_mode {
            return;
        }
        match open(job.mode, &job.url) {
            Ok(()) => {
                gate.opened = true;
                gate.message.clear();
            }
            Err(err) => {
                gate.message = err;
                gate.target = None;
                gate.active_mode = None;
            }
        }
    }

    /// Once an assisted page is launched, the old bag opener must never
    /// interrupt it, even if the assistant is subsequently stopped.
    pub fn blocks_legacy_open(&self) -> bool {
        let gate = self.gate.lock().unwrap_or_else(|e| e.into_inner());
        gate.preferences.enabled || gate.opening || gate.opened
    }

    pub fn prepare(&self, mode: CheckoutMode) -> Result<String, String> {
        let root = self.root.as_ref().map_err(Clone::clone)?;
        let url = match mode {
            CheckoutMode::Account => "https://www.apple.com/jp/shop/account/home",
            CheckoutMode::Guest => "https://www.apple.com/jp/shop/bag",
        };
        super::purchase_browser::open(root, mode, url)?;
        Ok(match mode {
            CheckoutMode::Account => "已请求打开账号专用窗口，请手动登录；程序尚未验证登录状态。",
            CheckoutMode::Guest => {
                "已请求打开全新游客临时窗口，不继承账号登录；本阶段尚未执行游客结账。"
            }
        }
        .into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use apw_core::model::Availability;
    use apw_core::purchase::product_key;
    use apw_core::watcher::TargetState;
    fn hit(part: &str) -> TargetState {
        TargetState {
            target: Target {
                locale: "ja_JP".into(),
                part_number: part.into(),
                store_number: "R1".into(),
                store_title: "store".into(),
                product_name: "phone".into(),
                companion_part: None,
                pickup_location: None,
            },
            availability: Availability::InStock,
            last_checked_ms: Some(10),
            consecutive_failures: 0,
        }
    }
    fn cycle(snapshot: Vec<TargetState>) -> Event {
        Event::CycleComplete {
            snapshot,
            next_check_in_secs: 30,
            paced: false,
            healthy: true,
        }
    }
    #[test]
    fn batch_priority_launches_once_and_monitor_restart_cannot_interrupt() {
        let catalog = Catalog::new();
        let a = hit("MK264J/A");
        let b = hit("MK274J/A");
        let mut settings = Settings {
            targets: vec![a.target.clone(), b.target.clone()],
            ..Default::default()
        };
        settings.purchase_assistant = PurchasePreferences {
            enabled: true,
            checkout_mode: CheckoutMode::Guest,
            priority: vec![product_key(&b.target), product_key(&a.target)],
        };
        let service = Service::new(Err("offline".into()), settings.purchase_assistant.clone());
        service.on_event(
            &Event::RunStateChanged { running: true },
            &settings,
            &catalog,
        );
        for state in [a.clone(), b.clone()] {
            assert!(
                service
                    .on_event(&Event::InStock { state }, &settings, &catalog)
                    .is_none()
            );
        }
        let job = service
            .on_event(&cycle(vec![a.clone(), b.clone()]), &settings, &catalog)
            .unwrap();
        assert!(job.url.contains("MK274J"));
        assert_eq!(job.mode, CheckoutMode::Guest);
        service.run_with(job, |_, _| Ok(()));
        assert_eq!(service.status(&settings, &catalog).phase, "opened");
        let mut stopped = settings.purchase_assistant.clone();
        stopped.enabled = false;
        service.configure(&stopped);
        assert!(service.blocks_legacy_open());
        service.configure(&settings.purchase_assistant);
        for running in [false, true] {
            service.on_event(&Event::RunStateChanged { running }, &settings, &catalog);
        }
        service.on_event(&Event::InStock { state: a.clone() }, &settings, &catalog);
        assert!(
            service
                .on_event(&cycle(vec![a]), &settings, &catalog)
                .is_none()
        );
    }
    #[test]
    fn changing_checkout_mode_cancels_old_jobs_and_failed_launch_can_be_retried() {
        let catalog = Catalog::new();
        let a = hit("MK264J/A");
        let mut settings = Settings {
            targets: vec![a.target.clone()],
            ..Default::default()
        };
        settings.purchase_assistant.enabled = true;
        let service = Service::new(Err("offline".into()), settings.purchase_assistant.clone());
        service.on_event(
            &Event::RunStateChanged { running: true },
            &settings,
            &catalog,
        );
        service.on_event(&Event::InStock { state: a.clone() }, &settings, &catalog);
        let old = service
            .on_event(&cycle(vec![a.clone()]), &settings, &catalog)
            .unwrap();
        let stale_settings = settings.clone();
        settings.purchase_assistant.checkout_mode = CheckoutMode::Guest;
        service.configure(&settings.purchase_assistant);
        service.run_with(old, |_, _| panic!("old account job must not launch"));
        service.on_event(
            &Event::InStock { state: a.clone() },
            &stale_settings,
            &catalog,
        );
        assert!(
            service
                .on_event(&cycle(vec![a.clone()]), &stale_settings, &catalog)
                .is_none()
        );
        service.on_event(&Event::InStock { state: a.clone() }, &settings, &catalog);
        let guest = service
            .on_event(&cycle(vec![a.clone()]), &settings, &catalog)
            .unwrap();
        assert_eq!(guest.mode, CheckoutMode::Guest);
        service.run_with(guest, |_, _| Err("fixture Chrome unavailable".into()));
        let status = service.status(&settings, &catalog);
        assert_eq!(status.phase, "error");
        assert!(status.message.contains("Chrome unavailable"));
        assert!(status.target.is_none());
        service.on_event(&Event::InStock { state: a.clone() }, &settings, &catalog);
        let retry = service
            .on_event(&cycle(vec![a]), &settings, &catalog)
            .unwrap();
        service.run_with(retry, |_, _| Ok(()));
        assert_eq!(service.status(&settings, &catalog).phase, "opened");
    }

    #[test]
    fn stopping_cancels_queued_open_without_closing_or_opening_any_browser() {
        let catalog = Catalog::new();
        let a = hit("MK264J/A");
        let mut settings = Settings {
            targets: vec![a.target.clone()],
            ..Default::default()
        };
        settings.purchase_assistant.enabled = true;
        let service = Service::new(Err("offline".into()), settings.purchase_assistant.clone());
        service.on_event(
            &Event::RunStateChanged { running: true },
            &settings,
            &catalog,
        );
        service.on_event(&Event::InStock { state: a.clone() }, &settings, &catalog);
        let job = service
            .on_event(&cycle(vec![a]), &settings, &catalog)
            .unwrap();
        settings.purchase_assistant.enabled = false;
        service.configure(&settings.purchase_assistant);
        service.run_with(job, |_, _| panic!("cancelled task must never launch"));
        assert_eq!(service.status(&settings, &catalog).phase, "disabled");
    }
}
