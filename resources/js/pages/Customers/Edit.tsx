import { Form, Link } from '@inertiajs/react';

import Field from '../../components/Field';
import AppLayout from '../../layouts/AppLayout';
import type { Customer } from '../../types';

interface Props {
    customer: Customer;
}

export default function Edit({ customer }: Props) {
    return (
        <AppLayout>
            <h1 className="text-xl font-semibold">Edit customer</h1>

            <Form
                action={`/customers/${customer.id}`}
                method="put"
                className="mt-4 max-w-lg space-y-4 rounded-lg border border-[#1b1b18]/10 bg-white p-6"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="Name" name="name" defaultValue={customer.name} errors={errors.name} required />
                        <Field
                            label="Email"
                            name="email"
                            type="email"
                            defaultValue={customer.email}
                            errors={errors.email}
                            required
                        />
                        <Field label="Phone" name="phone" defaultValue={customer.phone ?? ''} errors={errors.phone} />
                        <div className="flex items-center gap-3">
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded bg-[#1b1b18] px-4 py-2 text-sm text-white disabled:opacity-50"
                            >
                                Save
                            </button>
                            <Link href={`/customers/${customer.id}`} className="text-sm text-[#706f6c] hover:underline">
                                Cancel
                            </Link>
                        </div>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
