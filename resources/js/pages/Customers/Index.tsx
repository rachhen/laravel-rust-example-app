import { Form, Link } from '@inertiajs/react';

import Pagination from '../../components/Pagination';
import AppLayout from '../../layouts/AppLayout';
import type { Customer, CustomerFilters, Paginated } from '../../types';

interface Props {
    customers: Paginated<Customer>;
    filters: CustomerFilters;
}

export default function Index({ customers, filters }: Props) {
    return (
        <AppLayout>
            <div className="flex items-center justify-between">
                <h1 className="text-xl font-semibold">Customers</h1>
                <Link href="/customers/create" className="rounded bg-[#1b1b18] px-3 py-1.5 text-sm text-white">
                    New customer
                </Link>
            </div>

            <Form action="/customers" method="get" className="mt-4 flex flex-wrap items-center gap-2">
                <input
                    name="search"
                    defaultValue={filters.search ?? ''}
                    placeholder="Search name or email"
                    className="w-64 rounded border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm outline-none focus:border-[#1b1b18]"
                />
                <button
                    type="submit"
                    className="rounded border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm hover:border-[#1b1b18]"
                >
                    Search
                </button>
                {filters.search && (
                    <Link href="/customers" className="text-sm text-[#706f6c] hover:underline">
                        Clear
                    </Link>
                )}
            </Form>

            <div className="mt-4 overflow-hidden rounded-lg border border-[#1b1b18]/10 bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="bg-[#f5f5f4] text-[#706f6c]">
                        <tr>
                            <th className="px-4 py-2 font-medium">Name</th>
                            <th className="px-4 py-2 font-medium">Email</th>
                            <th className="px-4 py-2 font-medium">Phone</th>
                            <th className="px-4 py-2" />
                        </tr>
                    </thead>
                    <tbody>
                        {customers.data.map((customer) => (
                            <tr key={customer.id} className="border-t border-[#1b1b18]/5">
                                <td className="px-4 py-2">
                                    <Link href={`/customers/${customer.id}`} className="font-medium hover:underline">
                                        {customer.name}
                                    </Link>
                                </td>
                                <td className="px-4 py-2 text-[#706f6c]">{customer.email}</td>
                                <td className="px-4 py-2 text-[#706f6c]">{customer.phone ?? '—'}</td>
                                <td className="px-4 py-2 text-right">
                                    <Link
                                        href={`/customers/${customer.id}/edit`}
                                        className="text-[#706f6c] hover:underline"
                                    >
                                        Edit
                                    </Link>
                                </td>
                            </tr>
                        ))}
                        {customers.data.length === 0 && (
                            <tr>
                                <td colSpan={4} className="px-4 py-8 text-center text-[#706f6c]">
                                    {filters.search ? 'No customers match your search.' : 'No customers yet.'}
                                </td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>

            <Pagination links={customers.links} />
        </AppLayout>
    );
}
