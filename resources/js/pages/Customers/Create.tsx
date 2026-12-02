import { Form, Link } from '@inertiajs/react';

import Field from '../../components/Field';
import AppLayout from '../../layouts/AppLayout';

export default function Create() {
    return (
        <AppLayout>
            <h1 className="text-xl font-semibold">New customer</h1>

            <Form
                action="/customers"
                method="post"
                className="mt-4 max-w-lg space-y-4 rounded-lg border border-[#1b1b18]/10 bg-white p-6"
            >
                {({ errors, processing }) => (
                    <>
                        <Field label="Name" name="name" errors={errors.name} required />
                        <Field label="Email" name="email" type="email" errors={errors.email} required />
                        <Field label="Phone" name="phone" errors={errors.phone} />
                        <div className="flex items-center gap-3">
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded bg-[#1b1b18] px-4 py-2 text-sm text-white disabled:opacity-50"
                            >
                                Save
                            </button>
                            <Link href="/customers" className="text-sm text-[#706f6c] hover:underline">
                                Cancel
                            </Link>
                        </div>
                    </>
                )}
            </Form>
        </AppLayout>
    );
}
