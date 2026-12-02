import { Form, Link } from '@inertiajs/react';

import Field from '../../components/Field';

export default function Login() {
    return (
        <div className="flex min-h-screen items-center justify-center bg-[#fafafa] px-6 text-[#1b1b18]">
            <div className="w-full max-w-sm rounded-lg border border-[#1b1b18]/10 bg-white p-8">
                <h1 className="text-lg font-semibold">Sign in to OMS</h1>
                <p className="mt-1 text-sm text-[#706f6c]">Use your account to manage orders.</p>

                <Form action="/login" method="post" className="mt-6 space-y-4">
                    {({ errors, processing }) => (
                        <>
                            <Field label="Email" name="email" type="email" errors={errors.email} required />
                            <Field label="Password" name="password" type="password" errors={errors.password} required />
                            <label className="flex items-center gap-2 text-sm text-[#706f6c]">
                                <input
                                    type="checkbox"
                                    name="remember"
                                    value="1"
                                    className="rounded border-[#1b1b18]/20"
                                />
                                Remember me
                            </label>
                            <button
                                type="submit"
                                disabled={processing}
                                className="w-full rounded bg-[#1b1b18] px-4 py-2 text-sm text-white disabled:opacity-50"
                            >
                                Sign in
                            </button>
                        </>
                    )}
                </Form>

                <p className="mt-6 text-center text-sm text-[#706f6c]">
                    No account?{' '}
                    <Link href="/register" className="font-medium text-[#1b1b18] hover:underline">
                        Create one
                    </Link>
                </p>
            </div>
        </div>
    );
}
