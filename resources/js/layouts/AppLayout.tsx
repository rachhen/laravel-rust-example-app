import { Form, Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

import PlanBadge from '../components/PlanBadge';
import type { SharedProps } from '../types';

const navigation = [
    { href: '/dashboard', label: 'Dashboard' },
    { href: '/orders', label: 'Orders' },
    { href: '/products', label: 'Products' },
    { href: '/customers', label: 'Customers' },
    { href: '/settings', label: 'Settings' },
];

export default function AppLayout({ children }: { children: ReactNode }) {
    const page = usePage<SharedProps>();
    const status = page.props.status;
    const error = page.props.error;
    const user = page.props.user;
    const organization = page.props.organization;

    return (
        <div className="min-h-screen bg-[#fafafa] text-[#1b1b18]">
            <header className="border-b border-[#1b1b18]/10 bg-white">
                <div className="mx-auto flex max-w-6xl items-center gap-6 px-6 py-3">
                    <div className="flex items-center gap-3">
                        <Link href="/dashboard" className="text-sm font-semibold tracking-tight">
                            OMS
                        </Link>
                        {organization && (
                            <span className="flex items-center gap-2 border-l border-[#1b1b18]/10 pl-3">
                                <span className="text-sm text-[#706f6c]">{organization.name}</span>
                                <PlanBadge plan={organization.plan} />
                            </span>
                        )}
                    </div>
                    <nav className="flex items-center gap-4 text-sm">
                        {navigation.map((item) => (
                            <Link
                                key={item.href}
                                href={item.href}
                                className={
                                    page.url.startsWith(item.href)
                                        ? 'font-medium text-[#1b1b18]'
                                        : 'text-[#706f6c] transition hover:text-[#1b1b18]'
                                }
                            >
                                {item.label}
                            </Link>
                        ))}
                    </nav>

                    {user && (
                        <div className="ml-auto flex items-center gap-3 text-sm">
                            <span className="text-[#706f6c]">{user.name}</span>
                            <Form action="/logout" method="post">
                                {({ processing }) => (
                                    <button
                                        type="submit"
                                        disabled={processing}
                                        className="text-[#706f6c] hover:text-[#1b1b18] hover:underline disabled:opacity-50"
                                    >
                                        Log out
                                    </button>
                                )}
                            </Form>
                        </div>
                    )}
                </div>
            </header>

            <main className="mx-auto max-w-6xl px-6 py-8">
                {typeof error === 'string' && (
                    <div className="mb-6 rounded-md border border-red-200 bg-red-50 px-4 py-2 text-sm text-red-700">
                        {error}
                    </div>
                )}
                {typeof status === 'string' && (
                    <div className="mb-6 rounded-md border border-green-200 bg-green-50 px-4 py-2 text-sm text-green-700">
                        {status}
                    </div>
                )}
                {children}
            </main>
        </div>
    );
}
