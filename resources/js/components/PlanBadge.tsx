export default function PlanBadge({ plan }: { plan: string }) {
    const styles =
        plan === 'pro'
            ? 'border-indigo-200 bg-indigo-50 text-indigo-700'
            : 'border-slate-200 bg-slate-100 text-slate-600';

    return (
        <span className={`inline-flex rounded-full border px-2 py-0.5 text-xs font-medium capitalize ${styles}`}>
            {plan}
        </span>
    );
}
