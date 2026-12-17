interface Props {
    error: {
        status: number;
        message: string;
    };
}

export default function Error({ error }: Props) {
    return (
        <main className="flex flex-1 items-center justify-center gap-4 px-6 text-[#706f6c] dark:text-[#A1A09A]">
            <span className="border-r border-[#1b1b18]/10 pr-4 text-lg font-medium text-[#1b1b18] dark:border-[#EDEDEC]/10 dark:text-[#EDEDEC]">
                {error.status}
            </span>
            <p className="text-sm">{error.message}</p>
        </main>
    );
}
