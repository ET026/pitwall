import type { ReactNode } from 'react';

export default function SubmitButton({ processing, children }: { processing: boolean; children: ReactNode }) {
    return (
        <button
            type="submit"
            disabled={processing}
            className="cursor-pointer rounded-md bg-[#1b1b18] px-4 py-2 font-medium text-white hover:bg-black disabled:cursor-default disabled:opacity-60 dark:bg-[#EDEDEC] dark:text-[#1b1b18] dark:hover:bg-white"
        >
            {children}
        </button>
    );
}
