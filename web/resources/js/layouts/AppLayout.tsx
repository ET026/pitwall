import type { ReactNode } from 'react';

export default function AppLayout({ children }: { children: ReactNode }) {
    return (
        <div className="flex min-h-screen flex-col bg-[#FDFDFC] text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
            <div className="flex flex-1 flex-col">{children}</div>

            <footer className="px-6 py-8 text-center text-xs leading-5 text-[#706f6c] dark:text-[#A1A09A]">
                <p className="mx-auto max-w-2xl">
                    This website is unofficial and is not associated in any way with the Formula 1 companies. F1,
                    FORMULA ONE, FORMULA 1, FIA FORMULA ONE WORLD CHAMPIONSHIP, GRAND PRIX and related marks are trade
                    marks of Formula One Licensing B.V.
                </p>
            </footer>
        </div>
    );
}
