import { Form, usePage } from '@inertiajs/react';

import Field from '../../components/Field';
import PlanBadge from '../../components/PlanBadge';
import AppLayout from '../../layouts/AppLayout';
import type { Organization, SessionUser, SharedProps } from '../../types';

interface Props {
    organization: Organization;
    members: SessionUser[];
    workspaces: Organization[];
}

export default function Show({ organization, members, workspaces }: Props) {
    const currentUser = usePage<SharedProps>().props.user;

    return (
        <AppLayout>
            <h1 className="text-xl font-semibold">Workspace settings</h1>

            <div className="mt-6 grid gap-6 lg:grid-cols-2">
                <section className="rounded-lg border border-[#1b1b18]/10 bg-white p-5">
                    <h2 className="text-sm font-semibold">Workspace</h2>
                    <Form action="/settings/organization" method="put" className="mt-3 space-y-3">
                        {({ errors, processing }) => (
                            <>
                                <Field
                                    label="Name"
                                    name="name"
                                    defaultValue={organization.name}
                                    errors={errors.name}
                                    required
                                />
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded bg-[#1b1b18] px-4 py-2 text-sm text-white disabled:opacity-50"
                                >
                                    Save
                                </button>
                            </>
                        )}
                    </Form>
                </section>

                <section className="rounded-lg border border-[#1b1b18]/10 bg-white p-5">
                    <div className="flex items-center justify-between">
                        <h2 className="text-sm font-semibold">Plan</h2>
                        <PlanBadge plan={organization.plan} />
                    </div>
                    <p className="mt-3 text-sm text-[#706f6c]">
                        {organization.plan === 'pro'
                            ? 'Pro: unlimited products and orders.'
                            : 'Free: up to 5 products.'}
                    </p>
                    <Form action="/settings/plan" method="post" className="mt-4">
                        {({ processing }) => (
                            <>
                                <input type="hidden" name="plan" value={organization.plan === 'pro' ? 'free' : 'pro'} />
                                <button
                                    type="submit"
                                    disabled={processing}
                                    className="rounded border border-[#1b1b18]/15 bg-white px-4 py-2 text-sm hover:border-[#1b1b18] disabled:opacity-50"
                                >
                                    {organization.plan === 'pro' ? 'Downgrade to Free' : 'Upgrade to Pro'}
                                </button>
                            </>
                        )}
                    </Form>
                </section>
            </div>

            <section className="mt-6 rounded-lg border border-[#1b1b18]/10 bg-white p-5">
                <h2 className="text-sm font-semibold">Your workspaces</h2>
                <ul className="mt-3 divide-y divide-[#1b1b18]/5">
                    {workspaces.map((workspace) => (
                        <li key={workspace.id} className="flex items-center justify-between py-2 text-sm">
                            <div className="flex items-center gap-2">
                                <span className="font-medium">{workspace.name}</span>
                                <PlanBadge plan={workspace.plan} />
                                {workspace.id === organization.id && (
                                    <span className="text-xs text-[#706f6c]">(current)</span>
                                )}
                            </div>
                            {workspace.id !== organization.id && (
                                <Form action="/workspace" method="put">
                                    {({ processing }) => (
                                        <>
                                            <input type="hidden" name="organization_id" value={workspace.id} />
                                            <button
                                                type="submit"
                                                disabled={processing}
                                                className="text-xs text-[#706f6c] hover:underline"
                                            >
                                                Switch
                                            </button>
                                        </>
                                    )}
                                </Form>
                            )}
                        </li>
                    ))}
                </ul>
            </section>

            <section className="mt-6 max-w-lg rounded-lg border border-[#1b1b18]/10 bg-white p-5">
                <h2 className="text-sm font-semibold">Create a workspace</h2>
                <p className="mt-1 text-sm text-[#706f6c]">Start a new, separate workspace on the Free plan.</p>
                <Form action="/workspaces" method="post" className="mt-3 space-y-3">
                    {({ errors, processing }) => (
                        <>
                            <Field label="Workspace name" name="name" errors={errors.name} required />
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded bg-[#1b1b18] px-4 py-2 text-sm text-white disabled:opacity-50"
                            >
                                Create workspace
                            </button>
                        </>
                    )}
                </Form>
            </section>

            <section className="mt-6 rounded-lg border border-[#1b1b18]/10 bg-white p-5">
                <h2 className="text-sm font-semibold">Teammates</h2>
                <ul className="mt-3 divide-y divide-[#1b1b18]/5">
                    {members.map((member) => (
                        <li key={member.id} className="flex items-center justify-between py-2 text-sm">
                            <div>
                                <span className="font-medium">{member.name}</span>
                                <span className="ml-2 text-[#706f6c]">{member.email}</span>
                                {member.id === currentUser?.id && (
                                    <span className="ml-2 text-xs text-[#706f6c]">(you)</span>
                                )}
                            </div>
                            {member.id !== currentUser?.id && (
                                <Form action={`/settings/members/${member.id}`} method="delete">
                                    {({ processing }) => (
                                        <button
                                            type="submit"
                                            disabled={processing}
                                            onClick={(event) => {
                                                if (!window.confirm(`Remove ${member.name} from this workspace?`)) {
                                                    event.preventDefault();
                                                }
                                            }}
                                            className="text-xs text-red-600 hover:underline"
                                        >
                                            Remove
                                        </button>
                                    )}
                                </Form>
                            )}
                        </li>
                    ))}
                </ul>
            </section>

            <section className="mt-6 max-w-lg rounded-lg border border-[#1b1b18]/10 bg-white p-5">
                <h2 className="text-sm font-semibold">Add a teammate</h2>
                <p className="mt-1 text-sm text-[#706f6c]">
                    Set an initial password and share it with them — they can sign in immediately.
                </p>
                <Form action="/settings/members" method="post" className="mt-3 space-y-3">
                    {({ errors, processing }) => (
                        <>
                            <Field label="Name" name="name" errors={errors.name} required />
                            <Field label="Email" name="email" type="email" errors={errors.email} required />
                            <Field
                                label="Initial password"
                                name="password"
                                type="password"
                                errors={errors.password}
                                required
                            />
                            <button
                                type="submit"
                                disabled={processing}
                                className="rounded bg-[#1b1b18] px-4 py-2 text-sm text-white disabled:opacity-50"
                            >
                                Add teammate
                            </button>
                        </>
                    )}
                </Form>
            </section>
        </AppLayout>
    );
}
