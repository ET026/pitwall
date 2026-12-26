import type { ReactNode } from 'react';

export default function AuthPage({ title, children }: { title: string; children: ReactNode }) {
    return (
        <main className="flex flex-1 items-center justify-center px-6 py-16">
            <div className="flex w-full max-w-sm flex-col gap-6">
                <h1 className="font-serif text-4xl tracking-tight">{title}</h1>
                {children}
            </div>
        </main>
    );
}
