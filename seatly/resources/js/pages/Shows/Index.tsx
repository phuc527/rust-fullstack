// Danh sách suất chiếu. <Link> của Inertia ≈ <Link> của react-router: chuyển trang không reload.
import { Link } from '@inertiajs/react';

import AppLayout from '../../layouts/AppLayout';

interface ShowCard {
    id: number;
    title: string;
    starts_at: string;
    free_seats: number;
}

const dateFormat = new Intl.DateTimeFormat('vi-VN', { dateStyle: 'full', timeStyle: 'short' });

export default function Index({ shows }: { shows: ShowCard[] }) {
    return (
        <AppLayout>
            <h1 className="mb-4 text-xl font-semibold">Suất chiếu</h1>
            {shows.length === 0 ? (
                <p className="text-sm text-gray-500">Chưa có suất chiếu. Chạy `laravel db:seed`.</p>
            ) : (
                <ul className="flex flex-col gap-2">
                    {shows.map((show) => (
                        <li key={show.id}>
                            <Link
                                href={`/shows/${show.id}`}
                                className="flex items-center justify-between rounded-md border border-gray-300 px-4 py-3 hover:border-gray-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gray-900"
                            >
                                <span>
                                    <span className="block font-medium">{show.title}</span>
                                    <span className="block text-xs text-gray-600">
                                        {dateFormat.format(new Date(show.starts_at))}
                                    </span>
                                </span>
                                <span className="text-xs text-gray-600">Còn {show.free_seats} ghế</span>
                            </Link>
                        </li>
                    ))}
                </ul>
            )}
        </AppLayout>
    );
}
