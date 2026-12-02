import { Form, Link } from '@inertiajs/react';

import Pagination from '../../components/Pagination';
import StatusBadge from '../../components/StatusBadge';
import AppLayout from '../../layouts/AppLayout';
import { dateLabel, money } from '../../types';
import type { Order, OrderFilters, OrderStatus, Paginated } from '../../types';

interface Props {
    orders: Paginated<Order>;
    filters: OrderFilters;
}

const statuses: OrderStatus[] = ['pending', 'paid', 'fulfilling', 'shipped', 'delivered', 'cancelled'];

export default function Index({ orders, filters }: Props) {
    const filtered = Boolean(filters.search || filters.status);

    return (
        <AppLayout>
            <div className="flex items-center justify-between">
                <h1 className="text-xl font-semibold">Orders</h1>
                <Link href="/orders/create" className="rounded bg-[#1b1b18] px-3 py-1.5 text-sm text-white">
                    New order
                </Link>
            </div>

            <Form action="/orders" method="get" className="mt-4 flex flex-wrap items-center gap-2">
                <input
                    name="search"
                    defaultValue={filters.search ?? ''}
                    placeholder="Search customer"
                    className="w-56 rounded border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm outline-none focus:border-[#1b1b18]"
                />
                <select
                    name="status"
                    defaultValue={filters.status ?? ''}
                    className="rounded border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm capitalize outline-none focus:border-[#1b1b18]"
                >
                    <option value="">All statuses</option>
                    {statuses.map((status) => (
                        <option key={status} value={status}>
                            {status}
                        </option>
                    ))}
                </select>
                <button
                    type="submit"
                    className="rounded border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm hover:border-[#1b1b18]"
                >
                    Filter
                </button>
                {filtered && (
                    <Link href="/orders" className="text-sm text-[#706f6c] hover:underline">
                        Clear
                    </Link>
                )}
            </Form>

            <div className="mt-4 overflow-hidden rounded-lg border border-[#1b1b18]/10 bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="bg-[#f5f5f4] text-[#706f6c]">
                        <tr>
                            <th className="px-4 py-2 font-medium">Order</th>
                            <th className="px-4 py-2 font-medium">Customer</th>
                            <th className="px-4 py-2 font-medium">Status</th>
                            <th className="px-4 py-2 font-medium">Total</th>
                            <th className="px-4 py-2 font-medium">Placed</th>
                        </tr>
                    </thead>
                    <tbody>
                        {orders.data.map((order) => (
                            <tr key={order.id} className="border-t border-[#1b1b18]/5">
                                <td className="px-4 py-2">
                                    <Link href={`/orders/${order.id}`} className="font-medium hover:underline">
                                        #{order.id}
                                    </Link>
                                </td>
                                <td className="px-4 py-2 text-[#706f6c]">{order.customer?.name ?? '—'}</td>
                                <td className="px-4 py-2">
                                    <StatusBadge status={order.status} />
                                </td>
                                <td className="px-4 py-2">{money(order.total)}</td>
                                <td className="px-4 py-2 text-[#706f6c]">{dateLabel(order.placed_at)}</td>
                            </tr>
                        ))}
                        {orders.data.length === 0 && (
                            <tr>
                                <td colSpan={5} className="px-4 py-8 text-center text-[#706f6c]">
                                    {filtered ? 'No orders match your filters.' : 'No orders yet.'}
                                </td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>

            <Pagination links={orders.links} />
        </AppLayout>
    );
}
