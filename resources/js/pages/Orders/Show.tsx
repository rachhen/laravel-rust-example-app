import { Form, Link } from '@inertiajs/react';

import StatusBadge from '../../components/StatusBadge';
import AppLayout from '../../layouts/AppLayout';
import { dateLabel, money } from '../../types';
import type { Order, OrderStatus, Product } from '../../types';

interface Props {
    order: Order;
    products: Product[];
}

const statuses: OrderStatus[] = ['pending', 'paid', 'fulfilling', 'shipped', 'delivered', 'cancelled'];

export default function Show({ order, products }: Props) {
    const items = order.items ?? [];
    const shipments = order.shipments ?? [];
    const editable = order.status !== 'cancelled';

    return (
        <AppLayout>
            <div className="flex items-start justify-between">
                <div>
                    <div className="flex items-center gap-3">
                        <h1 className="text-xl font-semibold">Order #{order.id}</h1>
                        <StatusBadge status={order.status} />
                    </div>
                    <p className="mt-1 text-sm text-[#706f6c]">
                        {order.customer?.name ?? 'Unknown customer'} · placed {dateLabel(order.placed_at)}
                    </p>
                </div>
                <Form action={`/orders/${order.id}`} method="delete">
                    {({ processing }) => (
                        <button
                            type="submit"
                            disabled={processing}
                            onClick={(event) => {
                                if (
                                    !window.confirm('Delete this order? Reserved stock will be returned to inventory.')
                                ) {
                                    event.preventDefault();
                                }
                            }}
                            className="text-sm text-red-600 hover:underline"
                        >
                            Delete order
                        </button>
                    )}
                </Form>
            </div>

            <section className="mt-6 grid gap-6 lg:grid-cols-[2fr_1fr]">
                <div>
                    <div className="overflow-hidden rounded-lg border border-[#1b1b18]/10 bg-white">
                        <table className="w-full text-left text-sm">
                            <thead className="bg-[#f5f5f4] text-[#706f6c]">
                                <tr>
                                    <th className="px-4 py-2 font-medium">Product</th>
                                    <th className="px-4 py-2 font-medium">Qty</th>
                                    <th className="px-4 py-2 font-medium">Unit price</th>
                                    <th className="px-4 py-2 font-medium">Line total</th>
                                    <th className="px-4 py-2" />
                                </tr>
                            </thead>
                            <tbody>
                                {items.map((item) => (
                                    <tr key={item.id} className="border-t border-[#1b1b18]/5">
                                        <td className="px-4 py-2">{item.product?.name ?? '—'}</td>
                                        <td className="px-4 py-2">{item.quantity}</td>
                                        <td className="px-4 py-2">{money(item.unit_price)}</td>
                                        <td className="px-4 py-2">{money(Number(item.unit_price) * item.quantity)}</td>
                                        <td className="px-4 py-2 text-right">
                                            {editable && (
                                                <Form
                                                    action={`/orders/${order.id}/order-items/${item.id}`}
                                                    method="delete"
                                                >
                                                    {({ processing }) => (
                                                        <button
                                                            type="submit"
                                                            disabled={processing}
                                                            onClick={(event) => {
                                                                if (
                                                                    !window.confirm(
                                                                        'Remove this line item? Stock will be returned.',
                                                                    )
                                                                ) {
                                                                    event.preventDefault();
                                                                }
                                                            }}
                                                            className="text-xs text-red-600 hover:underline"
                                                        >
                                                            Remove
                                                        </button>
                                                    )}
                                                </Form>
                                            )}
                                        </td>
                                    </tr>
                                ))}
                                {items.length === 0 && (
                                    <tr>
                                        <td colSpan={5} className="px-4 py-6 text-center text-[#706f6c]">
                                            No line items yet.
                                        </td>
                                    </tr>
                                )}
                            </tbody>
                            <tfoot>
                                <tr className="border-t border-[#1b1b18]/10 bg-[#f5f5f4] font-medium">
                                    <td className="px-4 py-2" colSpan={3}>
                                        Total
                                    </td>
                                    <td className="px-4 py-2">{money(order.total)}</td>
                                    <td />
                                </tr>
                            </tfoot>
                        </table>
                    </div>

                    {!editable && (
                        <p className="mt-3 text-sm text-[#706f6c]">
                            This order is cancelled. Change its status to re-open it before editing line items.
                        </p>
                    )}
                </div>

                <div className="space-y-6">
                    <div className="rounded-lg border border-[#1b1b18]/10 bg-white p-4">
                        <h2 className="text-sm font-semibold">Update status</h2>
                        <Form action={`/orders/${order.id}`} method="put" className="mt-3 space-y-3">
                            {({ processing, errors }) => (
                                <>
                                    <select
                                        name="status"
                                        defaultValue={order.status}
                                        className="w-full rounded border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm capitalize"
                                    >
                                        {statuses.map((status) => (
                                            <option key={status} value={status}>
                                                {status}
                                            </option>
                                        ))}
                                    </select>
                                    {errors.status && (
                                        <span className="block text-xs text-red-600">{errors.status}</span>
                                    )}
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="w-full rounded bg-[#1b1b18] px-4 py-2 text-sm text-white disabled:opacity-50"
                                    >
                                        Save status
                                    </button>
                                </>
                            )}
                        </Form>
                    </div>

                    {editable && (
                        <div className="rounded-lg border border-[#1b1b18]/10 bg-white p-4">
                            <h2 className="text-sm font-semibold">Add line item</h2>
                            <Form action={`/orders/${order.id}/order-items`} method="post" className="mt-3 space-y-3">
                                {({ processing, errors }) => (
                                    <>
                                        <select
                                            name="product_id"
                                            required
                                            className="w-full rounded border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm"
                                        >
                                            <option value="">Select a product</option>
                                            {products.map((product) => (
                                                <option key={product.id} value={product.id}>
                                                    {product.name} — {money(product.price)}
                                                </option>
                                            ))}
                                        </select>
                                        {errors.product_id && (
                                            <span className="block text-xs text-red-600">{errors.product_id}</span>
                                        )}
                                        <input
                                            name="quantity"
                                            type="number"
                                            min={1}
                                            defaultValue={1}
                                            className="w-full rounded border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm"
                                        />
                                        {errors.quantity && (
                                            <span className="block text-xs text-red-600">{errors.quantity}</span>
                                        )}
                                        <button
                                            type="submit"
                                            disabled={processing}
                                            className="w-full rounded bg-[#1b1b18] px-4 py-2 text-sm text-white disabled:opacity-50"
                                        >
                                            Add item
                                        </button>
                                    </>
                                )}
                            </Form>
                        </div>
                    )}

                    <div className="rounded-lg border border-[#1b1b18]/10 bg-white p-4">
                        <h2 className="text-sm font-semibold">Add shipment</h2>
                        <Form action={`/orders/${order.id}/shipments`} method="post" className="mt-3 space-y-3">
                            {({ processing, errors }) => (
                                <>
                                    <input
                                        name="carrier"
                                        placeholder="Carrier"
                                        required
                                        className="w-full rounded border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm"
                                    />
                                    {errors.carrier && (
                                        <span className="block text-xs text-red-600">{errors.carrier}</span>
                                    )}
                                    <input
                                        name="tracking_number"
                                        placeholder="Tracking number (optional)"
                                        className="w-full rounded border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm"
                                    />
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="w-full rounded bg-[#1b1b18] px-4 py-2 text-sm text-white disabled:opacity-50"
                                    >
                                        Add shipment
                                    </button>
                                </>
                            )}
                        </Form>
                    </div>
                </div>
            </section>

            <section className="mt-8">
                <h2 className="text-sm font-semibold uppercase tracking-wide text-[#706f6c]">Shipments</h2>
                <div className="mt-3 space-y-3">
                    {shipments.map((shipment) => (
                        <div
                            key={shipment.id}
                            className="flex flex-wrap items-center justify-between gap-3 rounded-lg border border-[#1b1b18]/10 bg-white px-4 py-3 text-sm"
                        >
                            <div className="flex items-center gap-3">
                                <span className="font-medium">{shipment.carrier}</span>
                                <StatusBadge status={shipment.status} />
                                {shipment.tracking_number && (
                                    <span className="font-mono text-xs text-[#706f6c]">{shipment.tracking_number}</span>
                                )}
                            </div>
                            <div className="flex items-center gap-3">
                                <Form action={`/orders/${order.id}/shipments/${shipment.id}`} method="put">
                                    {({ processing }) => (
                                        <select
                                            name="status"
                                            defaultValue={shipment.status}
                                            onChange={(event) => event.currentTarget.form?.requestSubmit()}
                                            disabled={processing}
                                            className="rounded border border-[#1b1b18]/15 bg-white px-2 py-1 text-xs capitalize"
                                        >
                                            <option value="pending">pending</option>
                                            <option value="shipped">shipped</option>
                                            <option value="delivered">delivered</option>
                                        </select>
                                    )}
                                </Form>
                                <Form action={`/orders/${order.id}/shipments/${shipment.id}`} method="delete">
                                    {({ processing }) => (
                                        <button
                                            type="submit"
                                            disabled={processing}
                                            onClick={(event) => {
                                                if (!window.confirm('Remove this shipment?')) {
                                                    event.preventDefault();
                                                }
                                            }}
                                            className="text-xs text-red-600 hover:underline"
                                        >
                                            Remove
                                        </button>
                                    )}
                                </Form>
                            </div>
                        </div>
                    ))}
                    {shipments.length === 0 && <p className="text-sm text-[#706f6c]">No shipments yet.</p>}
                </div>
            </section>

            <div className="mt-8">
                <Link href="/orders" className="text-sm text-[#706f6c] hover:underline">
                    ← Back to orders
                </Link>
            </div>
        </AppLayout>
    );
}
