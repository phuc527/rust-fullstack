// Khung chung cho mọi trang: header + nội dung. Dùng ≈ <Layout> trong Next.js.
import { Link, usePage } from '@inertiajs/react';
import type { ReactNode } from 'react';

interface SharedProps {
    user: { id: number; name: string } | null;
    [key: string]: unknown;
}

const linkClass =
    'rounded text-sm text-gray-700 hover:text-gray-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gray-900';

export default function AppLayout({ children }: { children: ReactNode }) {
    // `user` do HandleInertiaRequests::share gửi kèm mọi trang (null nếu chưa đăng nhập).
    const { user } = usePage<SharedProps>().props;

    return (
        <div className="min-h-screen text-[#1b1b18]">
            <header className="border-b border-gray-200">
                <nav className="mx-auto flex max-w-xl items-center justify-between px-6 py-3">
                    <Link href="/" className={`font-semibold ${linkClass}`}>
                        Seatly
                    </Link>
                    {user ? (
                        <div className="flex items-center gap-3">
                            <span className="text-sm text-gray-600">{user.name}</span>
                            <Link href="/logout" method="post" as="button" className={`cursor-pointer ${linkClass}`}>
                                Đăng xuất
                            </Link>
                        </div>
                    ) : (
                        <div className="flex items-center gap-3">
                            <Link href="/login" className={linkClass}>
                                Đăng nhập
                            </Link>
                            <Link href="/register" className={linkClass}>
                                Đăng ký
                            </Link>
                        </div>
                    )}
                </nav>
            </header>
            <main className="mx-auto max-w-xl p-6">{children}</main>
        </div>
    );
}
