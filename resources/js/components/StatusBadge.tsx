const colors: Record<string, string> = {
    pending: 'border-amber-200 bg-amber-50 text-amber-700',
    paid: 'border-blue-200 bg-blue-50 text-blue-700',
    fulfilling: 'border-indigo-200 bg-indigo-50 text-indigo-700',
    shipped: 'border-purple-200 bg-purple-50 text-purple-700',
    delivered: 'border-green-200 bg-green-50 text-green-700',
    cancelled: 'border-red-200 bg-red-50 text-red-700',
};

export default function StatusBadge({ status }: { status: string }) {
    return (
        <span
            className={`inline-flex rounded-full border px-2 py-0.5 text-xs font-medium ${
                colors[status] ?? 'border-gray-200 bg-gray-50 text-gray-700'
            }`}
        >
            {status}
        </span>
    );
}
