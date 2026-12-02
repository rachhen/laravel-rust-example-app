import { Form, Link } from '@inertiajs/react';

import Field from '../../components/Field';

export default function Register() {
    return (
        <div className="flex min-h-screen items-center justify-center bg-[#fafafa] px-6 py-10 text-[#1b1b18]">
            <div className="w-full max-w-sm rounded-lg border border-[#1b1b18]/10 bg-white p-8">
                <h1 className="text-lg font-semibold">Create your workspace</h1>
                <p className="mt-1 text-sm text-[#706f6c]">Start on the Free plan. You can upgrade anytime.</p>

                <Form action="/register" method="post" className="mt-6 space-y-4">
                    {({ errors, processing }) => (
                        <>
                            <Field
                                label="Organization"
                                name="organization_name"
                                placeholder="Acme Inc."
                                errors={errors.organization_name}
                                required
                            />
                            <Field label="Your name" name="name" errors={errors.name} required />
                            <Field label="Email" name="email" type="email" errors={errors.email} required />
                            <Field label="Password" name="password" type="password" errors={errors.password} required />
                            <Field
                                label="Confirm password"
                                name="password_confirmation"
                                type="password"
                                errors={errors.password_confirmation}
                                required
                            />
                            <button
                                type="submit"
                                disabled={processing}
                                className="w-full rounded bg-[#1b1b18] px-4 py-2 text-sm text-white disabled:opacity-50"
                            >
                                Create account
                            </button>
                        </>
                    )}
                </Form>

                <p className="mt-6 text-center text-sm text-[#706f6c]">
                    Already have an account?{' '}
                    <Link href="/login" className="font-medium text-[#1b1b18] hover:underline">
                        Sign in
                    </Link>
                </p>
            </div>
        </div>
    );
}
