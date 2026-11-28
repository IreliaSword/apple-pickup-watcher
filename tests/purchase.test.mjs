import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import test from "node:test";
import { loadSource } from "./load-source.mjs";

const products = ["A", "B", "C", "D"].map((key) => ({ key: `ja_JP|${key}`, partNumber: key, title: `商品 ${key}`, storeTitles: ["选择的门店"] }));
function render(overrides = {}) {
  const saves = [], prepares = [], hooks = [];
  let cursor = 0;
  const props = {
    preferences: { enabled: false, checkoutMode: "account", priority: products.map((p) => p.key) },
    status: { message: "waiting", products }, busy: false, notice: null,
    onSave: async (preferences) => { saves.push(preferences); props.preferences = preferences; },
    onPrepare: async (mode) => { prepares.push(mode); }, ...overrides,
  };
  const component = loadSource("src/components/PurchaseAssistant.tsx", (specifier) => {
    if (specifier === "react") return { useState(initial) {
      const i = cursor++; if (!(i in hooks)) hooks[i] = initial;
      return [hooks[i], (value) => { hooks[i] = value; }];
    } };
    if (specifier.startsWith("@/components/") || specifier === "lucide-react") return new Proxy({}, { get: (_, key) => String(key) });
  }).PurchaseAssistant;
  function all(predicate) {
    cursor = 0; const matches = [];
    function walk(node) {
      if (!node || typeof node !== "object") return;
      if (predicate(node)) matches.push(node);
      const children = Array.isArray(node) ? node : node.props?.children;
      for (const child of Array.isArray(children) ? children : [children]) walk(child);
    }
    walk(component(props)); return matches;
  }
  function control(predicate) { const found = all(predicate); assert.ok(found.length); return found[0].props; }
  return { props, saves, prepares, all,
    rows: () => all((e) => e.props?.["data-purchase-key"]),
    mode: () => control((e) => e.props?.id === "purchase-checkout-mode"),
    switch: () => control((e) => e.props?.id === "purchase-enabled"),
    button: (label) => control((e) => e.type === "Button" && e.props.children === label),
    move: (label) => control((e) => e.props?.["aria-label"] === label),
  };
}

function transfer() {
  const values = new Map();
  return { setData: (key, value) => values.set(key, value), getData: (key) => values.get(key) ?? "" };
}

test("dragging can freely reorder all variants and preserves unrelated priority entries", async () => {
  const app = render(); app.props.preferences.priority.push("unsupported-kept");
  const dataTransfer = transfer(); const event = { dataTransfer, preventDefault() {} };
  app.rows()[0].props.onDragStart(event);
  app.rows()[3].props.onDrop(event);
  assert.deepEqual(app.saves.at(-1).priority, ["ja_JP|B", "ja_JP|C", "ja_JP|D", "ja_JP|A", "unsupported-kept"]);
  assert.deepEqual(app.rows().map((e) => e.props["data-purchase-key"]), ["ja_JP|B", "ja_JP|C", "ja_JP|D", "ja_JP|A"]);
  dataTransfer.setData("application/x-apw-product", "external-url");
  app.rows()[0].props.onDrop(event);
  assert.equal(app.saves.length, 1);
  app.props.busy = true;
  dataTransfer.setData("application/x-apw-product", "ja_JP|A"); app.rows()[0].props.onDrop(event);
  assert.equal(app.saves.length, 1);
});

test("keyboard buttons reorder without changing stores, and disable at list boundaries", () => {
  const app = render();
  assert.equal(app.move("上移 商品 A").disabled, true);
  assert.equal(app.move("下移 商品 D").disabled, true);
  app.move("上移 商品 B").onClick();
  assert.deepEqual(app.rows().map((e) => e.props["data-purchase-key"]), ["ja_JP|B", "ja_JP|A", "ja_JP|C", "ja_JP|D"]);
  assert.deepEqual(products[1].storeTitles, ["选择的门店"]);
});

test("account and guest paths have independent working preparation actions, and stop only disables the assistant", async () => {
  const app = render();
  await app.button("打开账号准备窗口").onClick();
  await app.mode().onChange({ target: { value: "guest" } });
  await app.button("打开全新游客窗口").onClick();
  assert.deepEqual(app.prepares, ["account", "guest"]);
  app.switch().onCheckedChange(true);
  await app.button("停止助手").onClick();
  assert.equal(app.saves.at(-1).enabled, false);
  assert.equal(app.saves.at(-1).checkoutMode, "guest");
  assert.deepEqual(app.saves.at(-1).priority, products.map((p) => p.key));
});

test("Windows native file-drop interception is disabled for HTML priority dragging", () => {
  const config = JSON.parse(readFileSync(new URL("../src-tauri/tauri.conf.json", import.meta.url), "utf8"));
  assert.equal(config.app.windows[0].dragDropEnabled, false);
});
