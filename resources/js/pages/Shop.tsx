import { Head, router, useForm } from '@inertiajs/react';
import { useEffect, useRef, useState, type FormEvent, type ReactNode } from 'react';

type Product = {
    id: number;
    name: string;
    category: string;
    unit: 'item' | 'gram';
    price_centavos: number;
    price_basis: number;
    stock: number;
    low_stock: number;
    active: boolean;
};
type SaleItem = {
    name: string;
    unit: string;
    quantity: number;
    price_centavos: number;
    price_basis: number;
    total_centavos: number;
};
type Sale = {
    checkout_key: string;
    id: number;
    total_centavos: number;
    cash_centavos: number;
    items: SaleItem[];
    sold_at: string;
};
type Props = { dailySales: number; shopName: string; products: Product[]; sales: Sale[] };
const money = (centavos: number) =>
    new Intl.NumberFormat('en-PH', { style: 'currency', currency: 'PHP' }).format(centavos / 100);
const amount = (p: Product, q: number) => Math.floor((p.price_centavos * q + p.price_basis / 2) / p.price_basis);
const unitLabel = (p: Product) => (p.unit === 'gram' ? `${p.price_basis} g` : 'item');
const emptyProduct = {
    name: '',
    category: '',
    unit: 'item' as 'item' | 'gram',
    price_centavos: 0,
    price_basis: 1,
    low_stock: 5,
    active: true,
};

function Errors({ errors }: { errors: Record<string, string> }) {
    const messages = Object.values(errors);
    return messages.length ? (
        <div className="error" role="alert">
            {messages.map((message, i) => (
                <p key={i}>{message}</p>
            ))}
        </div>
    ) : null;
}

function Modal({ title, children, close }: { title: string; children: ReactNode; close: () => void }) {
    const ref = useRef<HTMLDialogElement>(null);
    useEffect(() => {
        ref.current?.showModal();
    }, []);
    return (
        <dialog ref={ref} onCancel={close} onClose={close} aria-label={title}>
            <div className="dialog-heading">
                <h2>{title}</h2>
                <button type="button" onClick={close} aria-label="Close dialog">
                    Close
                </button>
            </div>
            {children}
        </dialog>
    );
}

function ProductEditor({
    product,
    categories,
    close,
}: {
    product: Product | null;
    categories: string[];
    close: () => void;
}) {
    const form = useForm(
        product
            ? {
                  name: product.name,
                  category: product.category,
                  unit: product.unit,
                  price_centavos: product.price_centavos,
                  price_basis: product.price_basis,
                  low_stock: product.low_stock,
                  active: product.active,
              }
            : emptyProduct,
    );
    const [price, setPrice] = useState(product ? (product.price_centavos / 100).toFixed(2) : '');
    function submit(e: FormEvent) {
        e.preventDefault();
        form.transform((data) => ({ ...data, price_centavos: Math.round(Number(price) * 100) }));
        const options = { onSuccess: close, preserveScroll: true };
        if (product) form.put(`/products/${product.id}`, options);
        else form.post('/products', options);
    }
    return (
        <Modal title={product ? 'Edit product' : 'Add product'} close={close}>
            <form onSubmit={submit} className="form-grid">
                <Errors errors={form.errors} />
                <label>
                    Product name
                    <input
                        required
                        maxLength={120}
                        value={form.data.name}
                        onChange={(e) => form.setData('name', e.target.value)}
                        placeholder="e.g. Iced latte, 16 oz"
                        autoFocus
                    />
                </label>
                <label>
                    Category
                    <input
                        required
                        list="categories"
                        maxLength={60}
                        value={form.data.category}
                        onChange={(e) => form.setData('category', e.target.value)}
                        placeholder="e.g. Coffee or Snacks"
                    />
                </label>
                <datalist id="categories">
                    {categories.map((c) => (
                        <option key={c} value={c} />
                    ))}
                </datalist>
                <div className="two-fields">
                    <label>
                        Sell by
                        <select
                            value={form.data.unit}
                            onChange={(e) =>
                                form.setData({
                                    ...form.data,
                                    unit: e.target.value as 'item' | 'gram',
                                    price_basis: e.target.value === 'item' ? 1 : 100,
                                })
                            }
                        >
                            <option value="item">Item / cup / pack</option>
                            <option value="gram">Weight in grams</option>
                        </select>
                    </label>
                    <label>
                        Price basis
                        <select
                            disabled={form.data.unit === 'item'}
                            value={form.data.price_basis}
                            onChange={(e) => form.setData('price_basis', Number(e.target.value))}
                        >
                            {(form.data.unit === 'gram' ? [1, 100, 1000] : [1]).map((n) => (
                                <option key={n} value={n}>
                                    {form.data.unit === 'gram' ? `${n} g` : '1 item'}
                                </option>
                            ))}
                        </select>
                    </label>
                </div>
                <div className="two-fields">
                    <label>
                        Price (PHP)
                        <input
                            required
                            type="number"
                            min="0.01"
                            max="1000000"
                            step="0.01"
                            value={price}
                            onChange={(e) => setPrice(e.target.value)}
                        />
                    </label>
                    <label>
                        Low-stock alert ({form.data.unit === 'gram' ? 'g' : 'items'})
                        <input
                            required
                            type="number"
                            min="0"
                            max="100000000"
                            step="1"
                            value={form.data.low_stock}
                            onChange={(e) => form.setData('low_stock', Number(e.target.value))}
                        />
                    </label>
                </div>
                <label className="check">
                    <input
                        type="checkbox"
                        checked={form.data.active}
                        onChange={(e) => form.setData('active', e.target.checked)}
                    />{' '}
                    Available in the POS
                </label>
                {!product && (
                    <p className="hint">
                        New products start with zero stock. Add your opening stock using Adjust stock.
                    </p>
                )}
                <button className="primary" disabled={form.processing}>
                    {form.processing ? 'Saving…' : 'Save product'}
                </button>
            </form>
        </Modal>
    );
}

function StockEditor({ product, close }: { product: Product; close: () => void }) {
    const form = useForm({ quantity: '', reason: '' });
    return (
        <Modal title={`Adjust stock: ${product.name}`} close={close}>
            <form
                className="form-grid"
                onSubmit={(e) => {
                    e.preventDefault();
                    form.post(`/products/${product.id}/stock`, { onSuccess: close, preserveScroll: true });
                }}
            >
                <p>
                    On hand:{' '}
                    <strong>
                        {product.stock.toLocaleString()} {product.unit === 'gram' ? 'g' : 'items'}
                    </strong>
                </p>
                <Errors errors={form.errors} />
                <label>
                    Quantity to add or remove
                    <input
                        autoFocus
                        required
                        type="number"
                        min="-100000000"
                        max="100000000"
                        step="1"
                        value={form.data.quantity}
                        onChange={(e) => form.setData('quantity', e.target.value)}
                        placeholder="500 to add, -50 to remove"
                    />
                </label>
                <label>
                    Reason
                    <input
                        required
                        maxLength={255}
                        value={form.data.reason}
                        onChange={(e) => form.setData('reason', e.target.value)}
                        placeholder="Opening stock, delivery, spoilage…"
                    />
                </label>
                <button className="primary" disabled={form.processing}>
                    {form.processing ? 'Saving…' : 'Save adjustment'}
                </button>
            </form>
        </Modal>
    );
}

export default function Shop({ products, sales, shopName, dailySales }: Props) {
    const [view, setView] = useState<'pos' | 'inventory' | 'sales'>('pos');
    const [search, setSearch] = useState('');
    const [category, setCategory] = useState('');
    const [editor, setEditor] = useState<Product | null | undefined>(undefined);
    const [stockProduct, setStockProduct] = useState<Product | null>(null);
    const [archive, setArchive] = useState<Product | null>(null);
    const [archiveBusy, setArchiveBusy] = useState(false);
    const [archiveErrors, setArchiveErrors] = useState<Record<string, string>>({});
    const [receipt, setReceipt] = useState<Sale | null>(null);
    const [theme, setTheme] = useState('light');
    const [checkoutNotice, setCheckoutNotice] = useState('');
    const checkout = useForm({
        checkout_key: '',
        cash_centavos: 0,
        items: [] as { product_id: number; quantity: number }[],
    });
    const [cash, setCash] = useState('');
    const categories = [...new Set(products.map((p) => p.category))].sort();
    const filtered = products.filter(
        (p) =>
            (view !== 'pos' || p.active) &&
            (!category || p.category === category) &&
            p.name.toLowerCase().includes(search.toLowerCase()),
    );
    const cart = checkout.data.items
        .map((item) => ({ ...item, product: products.find((p) => p.id === item.product_id) }))
        .filter((item): item is typeof item & { product: Product } => !!item.product);
    const total = cart.reduce((sum, item) => sum + amount(item.product, item.quantity), 0);
    const cashCentavos = Math.round(Number(cash) * 100);
    const invalidCart = cart.some(
        (item) =>
            !Number.isInteger(item.quantity) ||
            item.quantity < 1 ||
            item.quantity > item.product.stock ||
            !item.product.active,
    );
    const lowStock = products.filter((p) => p.active && p.stock <= p.low_stock).length;
    useEffect(() => {
        const saved = localStorage.getItem('shop-theme');
        if (saved === 'dark') setTheme('dark');
    }, []);
    useEffect(() => {
        document.documentElement.dataset.shopTheme = theme;
        localStorage.setItem('shop-theme', theme);
    }, [theme]);
    function setQuantity(id: number, quantity: number) {
        checkout.setData(
            'items',
            checkout.data.items.map((item) => (item.product_id === id ? { ...item, quantity } : item)),
        );
        checkout.clearErrors();
    }
    function addProduct(p: Product) {
        setCheckoutNotice('');
        const existing = checkout.data.items.find((item) => item.product_id === p.id);
        if (existing) setQuantity(p.id, Math.min(p.stock, existing.quantity + (p.unit === 'gram' ? p.price_basis : 1)));
        else
            checkout.setData('items', [
                ...checkout.data.items,
                { product_id: p.id, quantity: Math.min(p.stock, p.unit === 'gram' ? p.price_basis : 1) },
            ]);
    }
    function pay(e: FormEvent) {
        e.preventDefault();
        const key = checkout.data.checkout_key || crypto.randomUUID();
        checkout.setData('checkout_key', key);
        checkout.transform((data) => ({
            ...data,
            checkout_key: key,
            cash_centavos: cashCentavos,
            expected_total: total,
        }));
        checkout.post('/sales', {
            preserveScroll: true,
            onSuccess: (page) => {
                const updated = page.props.sales as Sale[];
                setReceipt(updated.find((sale) => sale.checkout_key === key) ?? null);
                checkout.reset();
                setCash('');
                setCheckoutNotice('Sale completed. Stock has been updated.');
            },
        });
    }
    return (
        <div className="shop-shell">
            <Head title="Inventory & POS" />
            <header className="shop-header">
                <div className="wordmark">
                    <span className="brand-rule" />
                    <div>
                        <strong>Counter</strong>
                        <span>{shopName}</span>
                    </div>
                </div>
                <div className="account-actions">
                    <button type="button" onClick={() => router.post('/logout')}>
                        Sign out
                    </button>
                    <button onClick={() => setTheme(theme === 'light' ? 'dark' : 'light')}>
                        {theme === 'light' ? 'Dark' : 'Light'} appearance
                    </button>
                </div>
            </header>
            <div className="workspace">
                <aside className="shop-sidebar">
                    <nav aria-label="Shop sections">
                        {(['pos', 'inventory', 'sales'] as const).map((tab) => (
                            <button
                                key={tab}
                                aria-current={view === tab ? 'page' : undefined}
                                onClick={() => {
                                    setView(tab);
                                    setSearch('');
                                    setCategory('');
                                }}
                            >
                                {tab === 'pos'
                                    ? 'Point of sale'
                                    : tab === 'inventory'
                                      ? 'Products & stock'
                                      : 'Sales history'}
                            </button>
                        ))}
                    </nav>
                    <div className="sidebar-note">
                        <strong>Every cup. Every gram.</strong>
                        <p>Price by the item or by weight. Keep your counter moving.</p>
                    </div>
                </aside>
                <main>
                    <div className="page-heading">
                        <div>
                            <p className="eyebrow">{shopName}</p>
                            <h1>
                                {view === 'pos'
                                    ? 'Let’s take an order.'
                                    : view === 'inventory'
                                      ? 'Products & stock'
                                      : 'Sales history'}
                            </h1>
                            <p>
                                {view === 'pos'
                                    ? 'Choose a product, enter the quantity, and collect payment.'
                                    : view === 'inventory'
                                      ? 'Set your prices and keep track of what’s on hand.'
                                      : `Today in Manila: ${money(dailySales)}. Showing the latest 100 receipts.`}
                            </p>
                        </div>
                        {view === 'inventory' && (
                            <button className="primary" onClick={() => setEditor(null)}>
                                Add product
                            </button>
                        )}
                    </div>
                    {checkoutNotice && (
                        <p className="success" role="status">
                            {checkoutNotice}
                        </p>
                    )}
                    {view !== 'sales' && (
                        <div className="toolbar">
                            <label className="search-label">
                                Search products
                                <input
                                    type="search"
                                    value={search}
                                    onChange={(e) => setSearch(e.target.value)}
                                    placeholder="Search by product name"
                                />
                            </label>
                            <label>
                                Category
                                <select value={category} onChange={(e) => setCategory(e.target.value)}>
                                    <option value="">All categories</option>
                                    {categories.map((c) => (
                                        <option key={c}>{c}</option>
                                    ))}
                                </select>
                            </label>
                            {view === 'inventory' && (
                                <p className="stock-summary">
                                    {lowStock} active {lowStock === 1 ? 'product needs' : 'products need'} stock
                                </p>
                            )}
                        </div>
                    )}
                    {view === 'pos' && (
                        <div className="pos-layout">
                            <section aria-label="Available products">
                                <div className="product-grid">
                                    {filtered.map((p) => (
                                        <button
                                            className="product-tile"
                                            key={p.id}
                                            disabled={p.stock === 0 || checkout.processing}
                                            onClick={() => addProduct(p)}
                                        >
                                            <span className="product-category">{p.category}</span>
                                            <strong>{p.name}</strong>
                                            <span className="product-price">
                                                {money(p.price_centavos)} <small>/ {unitLabel(p)}</small>
                                            </span>
                                            <span className={p.stock <= p.low_stock ? 'low-stock' : 'hint'}>
                                                {p.stock === 0
                                                    ? 'Out of stock'
                                                    : `${p.stock.toLocaleString()} ${p.unit === 'gram' ? 'g' : 'items'} available`}
                                            </span>
                                        </button>
                                    ))}
                                </div>
                                {!filtered.length && (
                                    <div className="empty">
                                        <h2>{products.length ? 'No matching products' : 'Your counter starts here'}</h2>
                                        <p>
                                            {products.length
                                                ? 'Try another search or category. Check Products & stock for inactive items.'
                                                : 'Add your coffee and chicharon, then record opening stock.'}
                                        </p>
                                        <button
                                            onClick={() => {
                                                setView('inventory');
                                                setSearch('');
                                                setCategory('');
                                            }}
                                        >
                                            Manage products
                                        </button>
                                    </div>
                                )}
                            </section>
                            <form className="cart-panel" onSubmit={pay}>
                                <div className="cart-heading">
                                    <h2>Current order</h2>
                                    <span>
                                        {cart.length} {cart.length === 1 ? 'product' : 'products'}
                                    </span>
                                </div>
                                <Errors errors={checkout.errors} />
                                {!cart.length && (
                                    <div className="empty cart-empty">
                                        <strong>Ready when you are.</strong>
                                        <p>Tap a product to add it to this order.</p>
                                    </div>
                                )}
                                <div className="cart-lines">
                                    {cart.map((item) => (
                                        <div className="cart-line" key={item.product_id}>
                                            <div className="line-heading">
                                                <strong>{item.product.name}</strong>
                                                <button
                                                    type="button"
                                                    className="text-button"
                                                    disabled={checkout.processing}
                                                    aria-label={`Remove ${item.product.name}`}
                                                    onClick={() =>
                                                        checkout.setData(
                                                            'items',
                                                            checkout.data.items.filter(
                                                                (i) => i.product_id !== item.product_id,
                                                            ),
                                                        )
                                                    }
                                                >
                                                    Remove
                                                </button>
                                            </div>
                                            <p className="hint">
                                                {money(item.product.price_centavos)} / {unitLabel(item.product)}
                                            </p>
                                            <div className="quantity-row">
                                                <label>
                                                    {item.product.unit === 'gram' ? 'Weight (g)' : 'Quantity'}
                                                    <input
                                                        required
                                                        type="number"
                                                        min="1"
                                                        max={item.product.stock}
                                                        step="1"
                                                        value={item.quantity || ''}
                                                        disabled={checkout.processing}
                                                        onChange={(e) =>
                                                            setQuantity(item.product_id, Number(e.target.value))
                                                        }
                                                    />
                                                </label>
                                                <strong>{money(amount(item.product, item.quantity))}</strong>
                                            </div>
                                            {item.quantity > item.product.stock && (
                                                <p className="low-stock">
                                                    Only {item.product.stock} available. Update this quantity.
                                                </p>
                                            )}
                                        </div>
                                    ))}
                                </div>
                                <div className="checkout-bottom">
                                    <div className="total-row">
                                        <span>Total</span>
                                        <strong>{money(total)}</strong>
                                    </div>
                                    <label>
                                        Cash received (PHP)
                                        <input
                                            required
                                            type="number"
                                            min={(total / 100).toFixed(2)}
                                            step="0.01"
                                            max="1000000000"
                                            value={cash}
                                            disabled={checkout.processing}
                                            onChange={(e) => setCash(e.target.value)}
                                            placeholder="0.00"
                                        />
                                    </label>
                                    <button
                                        type="button"
                                        className="text-button exact-cash"
                                        disabled={!cart.length || checkout.processing}
                                        onClick={() => setCash((total / 100).toFixed(2))}
                                    >
                                        Use exact amount
                                    </button>
                                    <div className="change-row">
                                        <span>{cashCentavos >= total ? 'Change' : 'Amount still due'}</span>
                                        <strong>{money(Math.abs(cashCentavos - total))}</strong>
                                    </div>
                                    <button
                                        className="primary pay-button"
                                        disabled={
                                            !cart.length ||
                                            invalidCart ||
                                            cashCentavos < total ||
                                            total <= 0 ||
                                            checkout.processing
                                        }
                                    >
                                        {checkout.processing ? 'Completing sale…' : `Complete sale · ${money(total)}`}
                                    </button>
                                    <p className="hint checkout-hint">
                                        Cash payment · Prices include your configured charges
                                    </p>
                                </div>
                            </form>
                        </div>
                    )}
                    {view === 'inventory' && (
                        <section className="inventory-list" aria-label="Product inventory">
                            {filtered.length ? (
                                <div className="table-scroll">
                                    <table>
                                        <thead>
                                            <tr>
                                                <th>Product</th>
                                                <th>Price</th>
                                                <th>On hand</th>
                                                <th>Status</th>
                                                <th>Actions</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {filtered.map((p) => (
                                                <tr key={p.id}>
                                                    <td>
                                                        <strong>{p.name}</strong>
                                                        <small>{p.category}</small>
                                                    </td>
                                                    <td>
                                                        {money(p.price_centavos)}
                                                        <small>per {unitLabel(p)}</small>
                                                    </td>
                                                    <td>
                                                        <strong className={p.stock <= p.low_stock ? 'low-stock' : ''}>
                                                            {p.stock.toLocaleString()}{' '}
                                                            {p.unit === 'gram' ? 'g' : 'items'}
                                                        </strong>
                                                        <small>Alert at {p.low_stock.toLocaleString()}</small>
                                                    </td>
                                                    <td>
                                                        {!p.active
                                                            ? 'Archived'
                                                            : p.stock === 0
                                                              ? 'Out of stock'
                                                              : p.stock <= p.low_stock
                                                                ? 'Low stock'
                                                                : 'Available'}
                                                    </td>
                                                    <td>
                                                        <div className="row-actions">
                                                            <button onClick={() => setStockProduct(p)}>
                                                                Adjust stock
                                                            </button>
                                                            <button onClick={() => setEditor(p)}>Edit</button>
                                                            {p.active && (
                                                                <button
                                                                    className="text-button"
                                                                    onClick={() => {
                                                                        setArchive(p);
                                                                        setArchiveErrors({});
                                                                    }}
                                                                >
                                                                    Archive
                                                                </button>
                                                            )}
                                                        </div>
                                                    </td>
                                                </tr>
                                            ))}
                                        </tbody>
                                    </table>
                                </div>
                            ) : (
                                <div className="empty">
                                    <h2>{products.length ? 'No matching products' : 'Add your first product'}</h2>
                                    <p>
                                        Define the name, category, selling unit, and price. Categories are yours to
                                        create.
                                    </p>
                                    <button className="primary" onClick={() => setEditor(null)}>
                                        Add product
                                    </button>
                                </div>
                            )}
                        </section>
                    )}
                    {view === 'sales' && (
                        <section className="inventory-list" aria-label="Recent sales">
                            {sales.length ? (
                                <div className="table-scroll">
                                    <table>
                                        <thead>
                                            <tr>
                                                <th>Receipt</th>
                                                <th>Sold at</th>
                                                <th>Products</th>
                                                <th>Total</th>
                                                <th>Action</th>
                                            </tr>
                                        </thead>
                                        <tbody>
                                            {sales.map((s) => (
                                                <tr key={s.id}>
                                                    <td>#{String(s.id).padStart(5, '0')}</td>
                                                    <td>
                                                        {new Date(s.sold_at.replace(' ', 'T') + 'Z').toLocaleString(
                                                            'en-PH',
                                                        )}
                                                    </td>
                                                    <td>{s.items.map((i) => i.name).join(', ')}</td>
                                                    <td>
                                                        <strong>{money(s.total_centavos)}</strong>
                                                    </td>
                                                    <td>
                                                        <button onClick={() => setReceipt(s)}>View receipt</button>
                                                    </td>
                                                </tr>
                                            ))}
                                        </tbody>
                                    </table>
                                </div>
                            ) : (
                                <div className="empty">
                                    <h2>No sales yet</h2>
                                    <p>Completed orders will appear here with their receipt.</p>
                                    <button onClick={() => setView('pos')}>Open point of sale</button>
                                </div>
                            )}
                        </section>
                    )}
                </main>
            </div>
            {editor !== undefined && (
                <ProductEditor product={editor} categories={categories} close={() => setEditor(undefined)} />
            )}
            {stockProduct && <StockEditor product={stockProduct} close={() => setStockProduct(null)} />}
            {archive && (
                <Modal title="Archive product?" close={() => setArchive(null)}>
                    <Errors errors={archiveErrors} />
                    <p>
                        {archive.name} will be removed from the POS. Its stock and past sales will be kept. You can
                        reactivate it by editing the product.
                    </p>
                    <div className="dialog-actions">
                        <button onClick={() => setArchive(null)}>Keep product</button>
                        <button
                            className="primary"
                            disabled={archiveBusy}
                            onClick={() => {
                                setArchiveBusy(true);
                                router.delete(`/products/${archive.id}`, {
                                    preserveScroll: true,
                                    onSuccess: () => setArchive(null),
                                    onError: setArchiveErrors,
                                    onFinish: () => setArchiveBusy(false),
                                });
                            }}
                        >
                            {archiveBusy ? 'Archiving…' : 'Archive product'}
                        </button>
                    </div>
                </Modal>
            )}
            {receipt && (
                <Modal title={`Receipt #${String(receipt.id).padStart(5, '0')}`} close={() => setReceipt(null)}>
                    <div className="receipt">
                        <p className="hint">
                            {new Date(receipt.sold_at.replace(' ', 'T') + 'Z').toLocaleString('en-PH')}
                        </p>
                        {receipt.items.map((item, i) => (
                            <div className="receipt-line" key={i}>
                                <span>
                                    <strong>{item.name}</strong>
                                    <small>
                                        {item.quantity} {item.unit === 'gram' ? 'g' : 'items'} ×{' '}
                                        {money(item.price_centavos)} /{' '}
                                        {item.unit === 'gram' ? `${item.price_basis} g` : 'item'}
                                    </small>
                                </span>
                                <strong>{money(item.total_centavos)}</strong>
                            </div>
                        ))}
                        <div className="total-row">
                            <span>Total</span>
                            <strong>{money(receipt.total_centavos)}</strong>
                        </div>
                        <div className="change-row">
                            <span>Cash</span>
                            <span>{money(receipt.cash_centavos)}</span>
                        </div>
                        <div className="change-row">
                            <span>Change</span>
                            <strong>{money(receipt.cash_centavos - receipt.total_centavos)}</strong>
                        </div>
                        <p className="hint">Sales record · Not a tax invoice</p>
                    </div>
                    <button className="primary print-button" onClick={() => window.print()}>
                        Print receipt
                    </button>
                </Modal>
            )}
        </div>
    );
}
