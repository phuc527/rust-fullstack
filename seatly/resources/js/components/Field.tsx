// Ô nhập dùng chung cho form đăng nhập / đăng ký: label + input + câu lỗi (nối bằng aria-describedby).
import type { InputHTMLAttributes } from 'react';

interface Props extends InputHTMLAttributes<HTMLInputElement> {
    label: string;
    name: string;
    error?: string;
}

export const submitClass =
    'rounded-md bg-gray-900 px-4 py-2 text-sm font-medium text-white hover:bg-gray-700 disabled:opacity-60 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gray-900';

export function Field({ label, name, error, type = 'text', ...input }: Props) {
    const errorId = `${name}-error`;

    return (
        <label className="flex flex-col gap-1 text-sm">
            <span className="font-medium">{label}</span>
            <input
                name={name}
                type={type}
                aria-invalid={error ? true : undefined}
                aria-describedby={error ? errorId : undefined}
                className="rounded-md border border-gray-400 px-3 py-2 focus-visible:outline-2 focus-visible:outline-offset-1 focus-visible:outline-gray-900 aria-invalid:border-red-600"
                {...input}
            />
            {error && (
                <span id={errorId} className="text-red-700">
                    {error}
                </span>
            )}
        </label>
    );
}
