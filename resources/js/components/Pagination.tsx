import { Link } from '@inertiajs/react';

import type { PaginationLink } from '../types';

export default function Pagination({ links }: { links: PaginationLink[] }) {
    if (links.length <= 3) {
        return null;
    }

    return (
        <nav className="mt-4 flex flex-wrap items-center gap-1 text-sm">
            {links.map((link, index) =>
                link.url ? (
                    <Link
                        key={index}
                        href={link.url}
                        className={`rounded border px-3 py-1 ${
                            link.active
                                ? 'border-[#1b1b18] bg-[#1b1b18] text-white'
                                : 'border-[#1b1b18]/10 bg-white text-[#706f6c] hover:text-[#1b1b18]'
                        }`}
                        dangerouslySetInnerHTML={{ __html: link.label }}
                    />
                ) : (
                    <span
                        key={index}
                        className="rounded border border-transparent px-3 py-1 text-[#706f6c]/50"
                        dangerouslySetInnerHTML={{ __html: link.label }}
                    />
                ),
            )}
        </nav>
    );
}
