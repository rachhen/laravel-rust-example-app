import { Form, Link } from '@inertiajs/react';

import Field from '../../components/Field';
import StatusBadge from '../../components/StatusBadge';
import AppLayout from '../../layouts/AppLayout';
import { dateLabel, money } from '../../types';
import type { Customer } from '../../types';

interface Props {
    customer: Customer;
}

export default function Show({ customer }: Props) {
    return (
        <AppLayout>
            <div className="flex items-center justify-between">
                <div>
                    <h1 className="text-xl font-semibold">{customer.name}</h1>
                    <p className="mt-1 text-sm text-[#706f6c]">
                        {customer.email}
                        {customer.phone ? ` · ${customer.phone}` : ''}
                    </p>
                </div>
                <div className="flex items-center gap-3 text-sm">
                    <Link href={`/customers/${customer.id}/edit`} className="text-[#706f6c] hover:underline">
                        Edit
                    </Link>
                    <Form action={`/customers/${customer.id}`} method="delete">
                        {({ processing }) => (
                            <button
                                type="submit"
                                disabled={processing}
                                onClick={(event) => {
                                    if (!window.confirm('Delete this customer and all their addresses and orders?')) {
                                        event.preventDefault();
                                    }
                                }}
                                className="text-red-600 hover:underline"
                            >
                                Delete
                            </button>
                        )}
                    </Form>
                </div>
            </div>

            <section className="mt-8">
                <h2 className="text-sm font-semibold uppercase tracking-wide text-[#706f6c]">Orders</h2>
                <div className="mt-3 overflow-hidden rounded-lg border border-[#1b1b18]/10 bg-white">
                    <table className="w-full text-left text-sm">
                        <thead className="bg-[#f5f5f4] text-[#706f6c]">
                            <tr>
                                <th className="px-4 py-2 font-medium">Order</th>
                                <th className="px-4 py-2 font-medium">Status</th>
                                <th className="px-4 py-2 font-medium">Total</th>
                                <th className="px-4 py-2 font-medium">Placed</th>
                            </tr>
                        </thead>
                        <tbody>
                            {(customer.orders ?? []).map((order) => (
                                <tr key={order.id} className="border-t border-[#1b1b18]/5">
                                    <td className="px-4 py-2">
                                        <Link href={`/orders/${order.id}`} className="font-medium hover:underline">
                                            #{order.id}
                                        </Link>
                                    </td>
                                    <td className="px-4 py-2">
                                        <StatusBadge status={order.status} />
                                    </td>
                                    <td className="px-4 py-2">{money(order.total)}</td>
                                    <td className="px-4 py-2 text-[#706f6c]">{dateLabel(order.placed_at)}</td>
                                </tr>
                            ))}
                            {(customer.orders ?? []).length === 0 && (
                                <tr>
                                    <td colSpan={4} className="px-4 py-6 text-center text-[#706f6c]">
                                        No orders yet.
                                    </td>
                                </tr>
                            )}
                        </tbody>
                    </table>
                </div>
            </section>

            <section className="mt-8 grid gap-6 lg:grid-cols-2">
                <div>
                    <h2 className="text-sm font-semibold uppercase tracking-wide text-[#706f6c]">Addresses</h2>
                    <ul className="mt-3 space-y-3">
                        {(customer.addresses ?? []).map((address) => (
                            <li key={address.id} className="rounded-lg border border-[#1b1b18]/10 bg-white p-4 text-sm">
                                <div className="flex items-center justify-between">
                                    <span className="font-medium capitalize">{address.kind}</span>
                                    <Form action={`/customers/${customer.id}/addresses/${address.id}`} method="delete">
                                        {({ processing }) => (
                                            <button
                                                type="submit"
                                                disabled={processing}
                                                onClick={(event) => {
                                                    if (!window.confirm('Remove this address?')) {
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
                                <p className="mt-2 text-[#706f6c]">
                                    {address.line_1}
                                    {address.line_2 ? `, ${address.line_2}` : ''}
                                    <br />
                                    {address.city}
                                    {address.state ? `, ${address.state}` : ''} {address.postcode}
                                    <br />
                                    {address.country}
                                </p>
                            </li>
                        ))}
                        {(customer.addresses ?? []).length === 0 && (
                            <li className="text-sm text-[#706f6c]">No addresses yet.</li>
                        )}
                    </ul>
                </div>

                <div>
                    <h2 className="text-sm font-semibold uppercase tracking-wide text-[#706f6c]">Add address</h2>
                    <Form
                        action={`/customers/${customer.id}/addresses`}
                        method="post"
                        className="mt-3 space-y-3 rounded-lg border border-[#1b1b18]/10 bg-white p-4"
                    >
                        {({ errors, processing }) => (
                            <>
                                <label className="block">
                                    <span className="mb-1 block text-sm font-medium">Kind</span>
                                    <select
                                        name="kind"
                                        className="w-full rounded border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm"
                                    >
                                        <option value="shipping">Shipping</option>
                                        <option value="billing">Billing</option>
                                    </select>
                                </label>
                                <Field label="Line 1" name="line_1" errors={errors.line_1} required />
                                <Field label="Line 2" name="line_2" errors={errors.line_2} />
                                <Field label="City" name="city" errors={errors.city} required />
                                <Field label="State" name="state" errors={errors.state} />
                                <Field label="Postcode" name="postcode" errors={errors.postcode} required />
                                <Field label="Country" name="country" errors={errors.country} required />
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded bg-[#1b1b18] px-4 py-2 text-sm text-white disabled:opacity-50"
                                >
                                    Add address
                                </button>
                            </>
                        )}
                    </Form>
                </div>
            </section>
        </AppLayout>
    );
}
