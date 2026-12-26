import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

export default function AppLayout({ children }: { children: ReactNode }) {
    const { auth, registration_open: registrationOpen, status } = usePage().props;

    return (
        <div className="flex min-h-screen flex-col bg-[#FDFDFC] text-[#1b1b18] dark:bg-[#0a0a0a] dark:text-[#EDEDEC]">
            <header className="flex flex-wrap items-center justify-between gap-4 px-6 py-4 text-sm">
                <Link href="/" className="font-serif text-xl">
                    Pitwall
                </Link>

                {auth !== undefined && (
                    <nav aria-label="Account" className="flex items-center gap-4">
                        {auth.user === null ? (
                            <>
                                <Link href="/login" className="hover:underline">
                                    Log in
                                </Link>
                                {registrationOpen === true && (
                                    <Link href="/register" className="hover:underline">
                                        Register
                                    </Link>
                                )}
                            </>
                        ) : (
                            <>
                                <span className="max-w-48 truncate">{auth.user.name}</span>
                                <Link href="/logout" method="post" className="cursor-pointer hover:underline">
                                    Log out
                                </Link>
                            </>
                        )}
                    </nav>
                )}
            </header>

            {typeof status === 'string' && (
                <p role="status" className="px-6 text-center text-sm">
                    {status}
                </p>
            )}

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
