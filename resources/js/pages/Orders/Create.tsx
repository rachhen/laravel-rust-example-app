import { useForm, Link } from '@inertiajs/react';
import type { FormEvent } from 'react';

import AppLayout from '../../layouts/AppLayout';
import type { Customer, Product } from '../../types';

interface Line {
    product_id: string;
    quantity: number;
}

interface FormData {
    customer_id: string;
    items: Line[];
}

interface Props {
    customers: Customer[];
    products: Product[];
}

export default function Create({ customers, products }: Props) {
    const { data, setData, post, processing, errors } = useForm<FormData>({
        customer_id: '',
        items: [{ product_id: '', quantity: 1 }],
    });

    function updateItem(index: number, patch: Partial<Line>) {
        setData(
            'items',
            data.items.map((item, position) => (position === index ? { ...item, ...patch } : item)),
        );
    }

    function addItem() {
        setData('items', [...data.items, { product_id: '', quantity: 1 }]);
    }

    function removeItem(index: number) {
        setData(
            'items',
            data.items.filter((_, position) => position !== index),
        );
    }

    function submit(event: FormEvent) {
        event.preventDefault();
        post('/orders');
    }

    return (
        <AppLayout>
            <h1 className="text-xl font-semibold">New order</h1>

            <form
                onSubmit={submit}
                className="mt-4 max-w-3xl space-y-6 rounded-lg border border-[#1b1b18]/10 bg-white p-6"
            >
                <label className="block">
                    <span className="mb-1 block text-sm font-medium">Customer</span>
                    <select
                        value={data.customer_id}
                        onChange={(event) => setData('customer_id', event.target.value)}
                        className="w-full rounded border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm"
                    >
                        <option value="">Select a customer</option>
                        {customers.map((customer) => (
                            <option key={customer.id} value={customer.id}>
                                {customer.name}
                            </option>
                        ))}
                    </select>
                    {errors.customer_id && (
                        <span className="mt-1 block text-xs text-red-600">{errors.customer_id}</span>
                    )}
                </label>

                <div className="space-y-3">
                    <div className="flex items-center justify-between">
                        <span className="text-sm font-medium">Line items</span>
                        <button type="button" onClick={addItem} className="text-sm text-[#706f6c] hover:underline">
                            Add item
                        </button>
                    </div>

                    {data.items.map((item, index) => (
                        <div key={index} className="space-y-1">
                            <div className="grid grid-cols-[1fr_110px_auto] items-center gap-2">
                                <select
                                    value={item.product_id}
                                    onChange={(event) => updateItem(index, { product_id: event.target.value })}
                                    className="rounded border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm"
                                >
                                    <option value="">Select a product</option>
                                    {products.map((product) => (
                                        <option key={product.id} value={product.id}>
                                            {product.name} — {product.price}
                                        </option>
                                    ))}
                                </select>
                                <input
                                    type="number"
                                    min={1}
                                    value={item.quantity}
                                    onChange={(event) => updateItem(index, { quantity: Number(event.target.value) })}
                                    className="rounded border border-[#1b1b18]/15 bg-white px-3 py-2 text-sm"
                                />
                                <button
                                    type="button"
                                    onClick={() => removeItem(index)}
                                    disabled={data.items.length === 1}
                                    className="rounded px-3 py-2 text-sm text-red-600 disabled:opacity-40"
                                >
                                    Remove
                                </button>
                            </div>
                            {(errors[`items.${index}.product_id`] || errors[`items.${index}.quantity`]) && (
                                <p className="text-xs text-red-600">
                                    {errors[`items.${index}.product_id`] ?? errors[`items.${index}.quantity`]}
                                </p>
                            )}
                        </div>
                    ))}

                    {errors.items && <span className="block text-xs text-red-600">{errors.items}</span>}
                </div>

                <div className="flex items-center gap-3">
                    <button
                        type="submit"
                        disabled={processing}
                        className="rounded bg-[#1b1b18] px-4 py-2 text-sm text-white disabled:opacity-50"
                    >
                        Place order
                    </button>
                    <Link href="/orders" className="text-sm text-[#706f6c] hover:underline">
                        Cancel
                    </Link>
                </div>
            </form>
        </AppLayout>
    );
}
