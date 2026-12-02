import { Link } from '@inertiajs/react';

import StatusBadge from '../../components/StatusBadge';
import AppLayout from '../../layouts/AppLayout';
import { dateLabel, money } from '../../types';
import type { Order } from '../../types';

interface Props {
    ordersCount: number;
    openOrders: number;
    revenue: string | null;
    customersCount: number;
    productsCount: number;
    recentOrders: Order[];
}

export default function Index({
    ordersCount,
    openOrders,
    revenue,
    customersCount,
    productsCount,
    recentOrders,
}: Props) {
    const stats = [
        { label: 'Revenue', value: money(revenue), hint: 'Non-cancelled orders' },
        { label: 'Open orders', value: String(openOrders), hint: `${ordersCount} total` },
        { label: 'Customers', value: String(customersCount), hint: 'In this workspace' },
        { label: 'Products', value: String(productsCount), hint: 'In this workspace' },
    ];

    return (
        <AppLayout>
            <div className="flex items-center justify-between">
                <h1 className="text-xl font-semibold">Dashboard</h1>
                <Link href="/orders/create" className="rounded bg-[#1b1b18] px-3 py-1.5 text-sm text-white">
                    New order
                </Link>
            </div>

            <div className="mt-6 grid gap-4 sm:grid-cols-2 lg:grid-cols-4">
                {stats.map((stat) => (
                    <div key={stat.label} className="rounded-lg border border-[#1b1b18]/10 bg-white p-4">
                        <p className="text-xs uppercase tracking-wide text-[#706f6c]">{stat.label}</p>
                        <p className="mt-2 text-2xl font-semibold">{stat.value}</p>
                        <p className="mt-1 text-xs text-[#706f6c]">{stat.hint}</p>
                    </div>
                ))}
            </div>

            <section className="mt-8">
                <div className="flex items-center justify-between">
                    <h2 className="text-sm font-semibold uppercase tracking-wide text-[#706f6c]">Recent orders</h2>
                    <Link href="/orders" className="text-sm text-[#706f6c] hover:underline">
                        View all
                    </Link>
                </div>

                <div className="mt-3 overflow-hidden rounded-lg border border-[#1b1b18]/10 bg-white">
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
                            {recentOrders.map((order) => (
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
                            {recentOrders.length === 0 && (
                                <tr>
                                    <td colSpan={5} className="px-4 py-8 text-center text-[#706f6c]">
                                        No orders yet. Place your first order to get started.
                                    </td>
                                </tr>
                            )}
                        </tbody>
                    </table>
                </div>
            </section>
        </AppLayout>
    );
}
