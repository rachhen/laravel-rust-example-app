import { Form, Link } from '@inertiajs/react';

import Pagination from '../../components/Pagination';
import AppLayout from '../../layouts/AppLayout';
import { money } from '../../types';
import type { Paginated, Product, ProductFilters } from '../../types';

interface Props {
    products: Paginated<Product>;
    filters: ProductFilters;
}

export default function Index({ products, filters }: Props) {
    return (
        <AppLayout>
            <div className="flex items-center justify-between">
                <h1 className="text-xl font-semibold">Products</h1>
                <Link href="/products/create" className="rounded bg-[#1b1b18] px-3 py-1.5 text-sm text-white">
                    New product
                </Link>
            </div>

            <Form action="/products" method="get" className="mt-4 flex flex-wrap items-center gap-2">
                <input
                    name="search"
                    defaultValue={filters.search ?? ''}
                    placeholder="Search name or SKU"
                    className="w-64 rounded border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm outline-none focus:border-[#1b1b18]"
                />
                <button
                    type="submit"
                    className="rounded border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm hover:border-[#1b1b18]"
                >
                    Search
                </button>
                {filters.search && (
                    <Link href="/products" className="text-sm text-[#706f6c] hover:underline">
                        Clear
                    </Link>
                )}
            </Form>

            <div className="mt-4 overflow-hidden rounded-lg border border-[#1b1b18]/10 bg-white">
                <table className="w-full text-left text-sm">
                    <thead className="bg-[#f5f5f4] text-[#706f6c]">
                        <tr>
                            <th className="px-4 py-2 font-medium">SKU</th>
                            <th className="px-4 py-2 font-medium">Name</th>
                            <th className="px-4 py-2 font-medium">Price</th>
                            <th className="px-4 py-2 font-medium">Stock</th>
                            <th className="px-4 py-2" />
                        </tr>
                    </thead>
                    <tbody>
                        {products.data.map((product) => {
                            const low = product.stock_quantity <= product.low_stock_threshold;
                            return (
                                <tr key={product.id} className="border-t border-[#1b1b18]/5">
                                    <td className="px-4 py-2 font-mono text-xs text-[#706f6c]">{product.sku}</td>
                                    <td className="px-4 py-2">{product.name}</td>
                                    <td className="px-4 py-2">{money(product.price)}</td>
                                    <td className="px-4 py-2">
                                        <span className={low ? 'font-medium text-red-600' : 'text-[#1b1b18]'}>
                                            {product.stock_quantity}
                                        </span>
                                        {low && <span className="ml-2 text-xs text-red-600">low</span>}
                                    </td>
                                    <td className="px-4 py-2 text-right">
                                        <Link
                                            href={`/products/${product.id}/edit`}
                                            className="text-[#706f6c] hover:underline"
                                        >
                                            Edit
                                        </Link>
                                    </td>
                                </tr>
                            );
                        })}
                        {products.data.length === 0 && (
                            <tr>
                                <td colSpan={5} className="px-4 py-8 text-center text-[#706f6c]">
                                    {filters.search ? 'No products match your search.' : 'No products yet.'}
                                </td>
                            </tr>
                        )}
                    </tbody>
                </table>
            </div>

            <Pagination links={products.links} />
        </AppLayout>
    );
}
