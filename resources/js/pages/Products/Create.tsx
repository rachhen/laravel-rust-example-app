import { Form, Link } from '@inertiajs/react';

import Field from '../../components/Field';
import AppLayout from '../../layouts/AppLayout';

export default function Create() {
    return (
        <AppLayout>
            <h1 className="text-xl font-semibold">New product</h1>

            <Form
                action="/products"
                method="post"
                className="mt-4 max-w-lg space-y-4 rounded-lg border border-[#1b1b18]/10 bg-white p-6"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="SKU" name="sku" errors={errors.sku} required />
                        <Field label="Name" name="name" errors={errors.name} required />
                        <Field
                            label="Price"
                            name="price"
                            type="text"
                            placeholder="9.99"
                            errors={errors.price}
                            required
                        />
                        <Field
                            label="Stock quantity"
                            name="stock_quantity"
                            type="number"
                            defaultValue={0}
                            min={0}
                            errors={errors.stock_quantity}
                            required
                        />
                        <Field
                            label="Low stock threshold"
                            name="low_stock_threshold"
                            type="number"
                            defaultValue={0}
                            min={0}
                            errors={errors.low_stock_threshold}
                            required
                        />
                        <div className="flex items-center gap-3">
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded bg-[#1b1b18] px-4 py-2 text-sm text-white disabled:opacity-50"
                            >
                                Save
                            </button>
                            <Link href="/products" className="text-sm text-[#706f6c] hover:underline">
                                Cancel
                            </Link>
                        </div>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
