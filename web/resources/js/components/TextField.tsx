import { type ComponentProps, useId } from 'react';

interface Props extends ComponentProps<'input'> {
    label: string;
    error?: string;
}

export default function TextField({ label, error, ...input }: Props) {
    const id = useId();
    const errorId = `${id}-error`;

    return (
        <div className="flex flex-col gap-1.5">
            <label htmlFor={id} className="text-sm font-medium">
                {label}
            </label>
            <input
                {...input}
                id={id}
                aria-invalid={error !== undefined}
                aria-describedby={error === undefined ? undefined : errorId}
                className="rounded-md border border-[#1b1b18]/20 bg-white px-3 py-2 aria-invalid:border-red-700 dark:border-[#EDEDEC]/20 dark:bg-[#161615] dark:aria-invalid:border-red-400"
            />
            {error !== undefined && (
                <p id={errorId} role="alert" className="text-sm text-red-700 dark:text-red-400">
                    {error}
                </p>
            )}
        </div>
    );
}
