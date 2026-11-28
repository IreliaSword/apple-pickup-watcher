import { useState } from "react";
import { ArrowDown, ArrowUp, GripVertical } from "lucide-react";
import { Button } from "@/components/ui/button";
import { Label } from "@/components/ui/label";
import { Switch } from "@/components/ui/switch";
import { DEFAULT_PURCHASE, moveProduct, orderedProducts } from "@/lib/purchase";
import type { CheckoutMode, PurchasePreferences, PurchaseStatus } from "@/lib/types";

interface Props {
  preferences?: PurchasePreferences;
  status: PurchaseStatus | null;
  busy: boolean;
  notice: string | null;
  onSave: (preferences: PurchasePreferences) => Promise<void>;
  onPrepare: (mode: CheckoutMode) => Promise<void>;
}

export function PurchaseAssistant({ preferences = DEFAULT_PURCHASE, status, busy, notice, onSave, onPrepare }: Props) {
  const [dragging, setDragging] = useState<string | null>(null);
  const products = orderedProducts(status?.products ?? [], preferences.priority);
  function move(from: string, to: string) {
    if (busy) return;
    const next = moveProduct(products, from, to);
    if (next === products) return;
    const visible = new Set(next.map((p) => p.key));
    void onSave({ ...preferences, priority: [...next.map((p) => p.key), ...preferences.priority.filter((key) => !visible.has(key))] });
  }
  return (
    <div className="grid gap-3">
      <div className="flex items-center justify-between gap-3">
        <Label htmlFor="purchase-enabled">到货后按优先级打开商品入口</Label>
        <Switch id="purchase-enabled" checked={preferences.enabled} disabled={busy}
          onCheckedChange={(enabled) => void onSave({ ...preferences, enabled })} />
      </div>
      <p className="text-muted-foreground text-xs">第一阶段：日本站 iPhone Duo 512GB / 1TB。仅开页，不加购、不提交资料或订单，不代表已买到。数量 1、不换购、不加 AppleCare 留待后续加购阶段实现。</p>
      <div className="grid gap-1.5">
        <Label htmlFor="purchase-checkout-mode">结账路径准备</Label>
        <select id="purchase-checkout-mode" className="border-input bg-background rounded-md border p-2 text-sm"
          value={preferences.checkoutMode} disabled={busy}
          onChange={(event) => void onSave({ ...preferences, checkoutMode: event.target.value as CheckoutMode })}>
          <option value="account">Apple Account（提前手动登录）</option>
          <option value="guest">游客（全新临时会话）</option>
        </select>
        <p className="text-muted-foreground text-xs">两条路径使用不同的 Chrome 资料目录，不继承应用代理池；仍受本机 VPN 和路由器出口影响。游客每次启动全新临时会话，不复用准备窗口。此处选择的是后续结账路径，本阶段不自动点击登录或游客结账按钮。</p>
        <div className="flex flex-wrap gap-2">
          <Button variant="outline" size="sm" disabled={busy} onClick={() => void onPrepare(preferences.checkoutMode)}>
            {preferences.checkoutMode === "account" ? "打开账号准备窗口" : "打开全新游客窗口"}
          </Button>
          <Button variant="outline" size="sm" disabled={busy || !preferences.enabled}
            onClick={() => void onSave({ ...preferences, enabled: false })}>停止助手</Button>
        </div>
      </div>
      <div className="grid gap-2">
        <Label>商品优先级（从上到下；拖动调整）</Label>
        <p className="text-muted-foreground text-xs">只列出已加入监控的日本 Duo 512GB / 1TB，同一 SKU 的门店合并展示。默认沿用添加顺序，不替你决定容量或颜色优先级。只选择当前命中的已监控门店。</p>
        {products.length === 0 && <p className="text-muted-foreground text-sm">请先把支持的日本商品和自提门店加入监控。</p>}
        <ol className="grid gap-2" aria-label="购买商品优先级">
          {products.map((product, index) => (
            <li key={product.key} data-purchase-key={product.key} draggable={!busy}
              aria-label={`优先级 ${index + 1}：${product.title}`}
              className={`border-input flex min-w-0 items-center gap-2 rounded-md border p-2 ${dragging === product.key ? "opacity-50" : ""}`}
              onDragStart={(event) => {
                setDragging(product.key);
                event.dataTransfer.effectAllowed = "move";
                event.dataTransfer.setData("application/x-apw-product", product.key);
              }}
              onDragOver={(event) => { if (!busy) { event.preventDefault(); event.dataTransfer.dropEffect = "move"; } }}
              onDrop={(event) => {
                event.preventDefault(); setDragging(null);
                move(event.dataTransfer.getData("application/x-apw-product"), product.key);
              }}
              onDragEnd={() => setDragging(null)}>
              <GripVertical className="text-muted-foreground size-4 shrink-0" aria-hidden="true" />
              <span className="text-muted-foreground w-4 shrink-0 text-xs">{index + 1}</span>
              <div className="min-w-0 flex-1">
                <p className="break-words text-sm">{product.title}</p>
                <p className="text-muted-foreground break-words text-xs">{product.partNumber} · {product.storeTitles.join("、")}</p>
              </div>
              <div className="flex shrink-0 gap-1">
                <Button variant="ghost" size="icon-sm" aria-label={`上移 ${product.title}`} disabled={busy || index === 0}
                  onClick={() => move(product.key, products[index - 1]?.key ?? product.key)}><ArrowUp /></Button>
                <Button variant="ghost" size="icon-sm" aria-label={`下移 ${product.title}`} disabled={busy || index === products.length - 1}
                  onClick={() => move(product.key, products[index + 1]?.key ?? product.key)}><ArrowDown /></Button>
              </div>
            </li>
          ))}
        </ol>
        <p className="text-muted-foreground text-xs">買取価格暂未接入。后续可展示参考价格，仍由你手动排序。</p>
      </div>
      <p role="status" className="text-muted-foreground text-xs">{status?.message ?? "等待后台助手状态。"}</p>
      {status?.target && <p className="text-xs">已锁定：{status.target.productName} · {status.target.storeTitle} · {status.activeMode === "guest" ? "游客路径" : "账号路径"}</p>}
      {notice && <p role="status" className="text-xs">{notice}</p>}
      <p className="text-muted-foreground text-xs">每次应用启动最多自动打开一个 SKU 入口，暂停／重启监控不会重复开页。Chrome 启动不等于页面已加载或配置已核验；请在网页核对商品。已开页后，即使停止助手，本次运行也不会恢复旧的自动打开购物袋。停止不会关闭浏览器。</p>
    </div>
  );
}
