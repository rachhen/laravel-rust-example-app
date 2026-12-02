import { Form, Link } from '@inertiajs/react';

import Field from '../../components/Field';
import AppLayout from '../../layouts/AppLayout';
import type { Product } from '../../types';

interface Props {
    product: Product;
}

export default function Edit({ product }: Props) {
    return (
        <AppLayout>
            <h1 className="text-xl font-semibold">Edit product</h1>

            <Form
                action={`/products/${product.id}`}
                method="put"
                className="mt-4 max-w-lg space-y-4 rounded-lg border border-[#1b1b18]/10 bg-white p-6"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="SKU" name="sku" defaultValue={product.sku} errors={errors.sku} required />
                        <Field label="Name" name="name" defaultValue={product.name} errors={errors.name} required />
                        <Field label="Price" name="price" defaultValue={product.price} errors={errors.price} required />
                        <Field
                            label="Stock quantity"
                            name="stock_quantity"
                            type="number"
                            defaultValue={product.stock_quantity}
                            min={0}
                            errors={errors.stock_quantity}
                            required
                        />
                        <Field
                            label="Low stock threshold"
                            name="low_stock_threshold"
                            type="number"
                            defaultValue={product.low_stock_threshold}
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

            <Form action={`/products/${product.id}`} method="delete" className="mt-6 max-w-lg">
                {({ processing }) => (
                    <button
                        type="submit"
                        disabled={processing}
                        onClick={(event) => {
                            if (!window.confirm('Delete this product?')) {
                                event.preventDefault();
                            }
                        }}
                        className="text-sm text-red-600 hover:underline"
                    >
                        Delete product
                    </button>
                )}
            </Form>
        </AppLayout>
    );
}
