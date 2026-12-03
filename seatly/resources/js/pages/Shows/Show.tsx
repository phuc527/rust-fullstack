// Sơ đồ ghế của 1 suất chiếu.
import { Link, router, usePage } from '@inertiajs/react';
import { useState } from 'react';

import AppLayout from '../../layouts/AppLayout';

type SeatStatus = 'free' | 'held' | 'booked';

interface Seat {
    id: number;
    label: string;
    row: string;
    number: number;
    status: SeatStatus;
}

interface Show {
    id: number;
    title: string;
    starts_at: string;
}

// Record<SeatStatus, ...>: thiếu 1 trạng thái là TS báo lỗi (giống `match` đủ case của Rust).
const STATUS: Record<SeatStatus, { label: string; className: string }> = {
    free: { label: 'Trống', className: 'border-gray-400 bg-white' },
    held: { label: 'Đang giữ', className: 'border-amber-500 bg-amber-400 text-[#1b1b18]' },
    booked: { label: 'Đã đặt', className: 'border-red-600 bg-red-600 text-white' },
};

const dateFormat = new Intl.DateTimeFormat('vi-VN', { dateStyle: 'full', timeStyle: 'short' });

export default function Show({ show, seats }: { show: Show; seats: Seat[] }) {
    const { toast, error } = usePage().flash;
    // Optimistic UI: đổi màu NGAY khi click, không đợi server. Server trả về → props mới thay thế;
    // server từ chối → props cũ giữ nguyên → ghế tự "rollback" về màu thật.
    const [pending, setPending] = useState<Record<number, SeatStatus>>({});

    // Ghế trống → POST (đặt), ghế đã đặt → DELETE (gỡ). Handler redirect back → trang tự nhận props mới.
    function toggle(seat: Seat) {
        const url = `/seats/${seat.id}/booking`;
        const options = {
            preserveScroll: true,
            onFinish: () => setPending(({ [seat.id]: _done, ...rest }) => rest),
        };

        if (seat.status === 'booked') {
            setPending((p) => ({ ...p, [seat.id]: 'free' }));
            router.delete(url, options);
        } else {
            setPending((p) => ({ ...p, [seat.id]: 'booked' }));
            router.post(url, {}, options);
        }
    }

    return (
        <AppLayout>
            <Link
                href="/"
                className="rounded text-sm text-gray-600 hover:text-gray-900 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gray-900"
            >
                ← Tất cả suất chiếu
            </Link>
            <h1 className="mt-2 text-xl font-semibold">{show.title}</h1>
            <p className="mb-4 text-sm text-gray-600">{dateFormat.format(new Date(show.starts_at))}</p>
            {typeof toast === 'string' && (
                <p role="status" className="mb-4 rounded bg-gray-900 px-3 py-2 text-sm text-white">
                    {toast}
                </p>
            )}
            {typeof error === 'string' && (
                <p role="alert" className="mb-4 rounded border border-red-300 bg-red-50 px-3 py-2 text-sm text-red-800">
                    {error}
                </p>
            )}
            <ul className="mb-4 flex gap-4 text-xs">
                {(Object.keys(STATUS) as SeatStatus[]).map((status) => (
                    <li key={status} className="flex items-center gap-1.5">
                        <span className={`inline-block size-3 rounded-sm border ${STATUS[status].className}`} />
                        {STATUS[status].label}
                    </li>
                ))}
            </ul>
            <div className="mb-4 rounded bg-gray-100 py-1 text-center text-xs tracking-[.2em]">MÀN HÌNH</div>
            {seats.length === 0 ? (
                <p className="text-sm text-gray-500">Suất này chưa có ghế.</p>
            ) : (
                <div className="grid grid-cols-10 gap-1.5">
                    {seats.map((seat) => {
                        const isPending = seat.id in pending;
                        const status = pending[seat.id] ?? seat.status;

                        return (
                            <button
                                key={seat.id}
                                type="button"
                                onClick={() => toggle(seat)}
                                disabled={status === 'held' || isPending}
                                aria-busy={isPending}
                                aria-label={`${seat.label} — ${STATUS[status].label}`}
                                title={`${seat.label} — ${STATUS[status].label}`}
                                className={`rounded-md border py-2.5 text-center text-xs enabled:cursor-pointer enabled:hover:border-gray-900 disabled:cursor-not-allowed focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gray-900 ${isPending ? 'opacity-60' : ''} ${STATUS[status].className}`}
                            >
                                {seat.label}
                            </button>
                        );
                    })}
                </div>
            )}
        </AppLayout>
    );
}
