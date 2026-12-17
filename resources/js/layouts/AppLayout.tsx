import { usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

// Shared props from `HandleInertiaRequests::share` in src/http/middleware/handle_inertia_requests.rs.
type SharedProps = {
    name: string;
    totalMessages: number;
};

export default function AppLayout({ children }: { children: ReactNode }) {
    const { name, totalMessages } = usePage<SharedProps>().props;

    return (
        <div className="min-h-screen bg-[#FDFDFC] text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
            <header className="border-b border-[#e3e3e0] px-6 py-3 dark:border-[#3E3E3A]">
                <div className="mx-auto flex max-w-2xl items-center justify-between">
                    <span className="text-sm font-medium">{name}</span>
                    <span className="rounded-full bg-[#1b1b18] px-3 py-1 text-xs font-medium text-white dark:bg-[#EDEDEC] dark:text-[#1b1b18]">
                        Duvarda {totalMessages} selam var
                    </span>
                </div>
            </header>
            {children}
        </div>
    );
}
