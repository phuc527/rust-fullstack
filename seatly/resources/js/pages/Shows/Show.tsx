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
    price: number;
}

// Record<SeatStatus, ...>: thiếu 1 trạng thái là TS báo lỗi (giống `match` đủ case của Rust).
const STATUS: Record<SeatStatus, { label: string; className: string }> = {
    free: { label: 'Trống', className: 'border-gray-400 bg-white' },
    held: { label: 'Đang giữ', className: 'border-amber-500 bg-amber-400 text-[#1b1b18]' },
    booked: { label: 'Đã đặt', className: 'border-red-600 bg-red-600 text-white' },
};

const money = new Intl.NumberFormat('vi-VN', { style: 'currency', currency: 'VND' });
const MAX_SEATS = 8; // khớp max_items(8) ở PlaceOrder

const dateFormat = new Intl.DateTimeFormat('vi-VN', { dateStyle: 'full', timeStyle: 'short' });

export default function Show({ show, seats }: { show: Show; seats: Seat[] }) {
    const { toast, error } = usePage().flash;
    // Optimistic UI: đổi màu NGAY khi click, không đợi server. Server trả về → props mới thay thế;
    // server từ chối → props cũ giữ nguyên → ghế tự "rollback" về màu thật.
    const [pending, setPending] = useState<Record<number, SeatStatus>>({});
    // Giỏ ghế: ghế trống bấm vào thì chọn/bỏ chọn, chưa gọi server. Bấm "Đặt" mới gửi cả giỏ 1 lần.
    const [cart, setCart] = useState<number[]>([]);
    const [ordering, setOrdering] = useState(false);
    const total = cart.length * show.price;

    // Ghế đã đặt → DELETE (gỡ, optimistic). Ghế trống → vào/ra giỏ.
    function toggle(seat: Seat) {
        if (seat.status !== 'booked') {
            setCart((c) =>
                c.includes(seat.id) ? c.filter((id) => id !== seat.id) : c.length < MAX_SEATS ? [...c, seat.id] : c,
            );
            return;
        }

        setPending((p) => ({ ...p, [seat.id]: 'free' }));
        router.delete(`/seats/${seat.id}/booking`, {
            preserveScroll: true,
            onFinish: () => setPending(({ [seat.id]: _done, ...rest }) => rest),
        });
    }

    function placeOrder() {
        router.post(
            `/shows/${show.id}/orders`,
            { seat_ids: cart },
            {
                preserveScroll: true,
                onStart: () => setOrdering(true),
                onFinish: () => {
                    setOrdering(false);
                    setCart([]);
                },
            },
        );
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
            <p className="mb-4 text-sm text-gray-600">
                {dateFormat.format(new Date(show.starts_at))} · {money.format(show.price)}/ghế
            </p>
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
                        const selected = cart.includes(seat.id);

                        return (
                            <button
                                key={seat.id}
                                type="button"
                                onClick={() => toggle(seat)}
                                disabled={status === 'held' || isPending}
                                aria-busy={isPending}
                                aria-pressed={status === 'free' ? selected : undefined}
                                aria-label={`${seat.label} — ${STATUS[status].label}`}
                                title={`${seat.label} — ${STATUS[status].label}`}
                                className={`rounded-md border py-2.5 text-center text-xs enabled:cursor-pointer enabled:hover:border-gray-900 disabled:cursor-not-allowed focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gray-900 ${isPending ? 'opacity-60' : ''} ${STATUS[status].className} ${selected ? 'border-gray-900 bg-gray-900 text-white' : ''}`}
                            >
                                {seat.label}
                            </button>
                        );
                    })}
                </div>
            )}
            <div className="sticky bottom-0 mt-4 flex items-center justify-between gap-3 rounded border border-gray-300 bg-white px-3 py-2 text-sm">
                <p aria-live="polite">
                    {cart.length === 0 ? (
                        'Chọn ghế trống để đặt'
                    ) : (
                        <>
                            {cart.length} ghế · <strong>{money.format(total)}</strong>
                        </>
                    )}
                </p>
                <button
                    type="button"
                    onClick={placeOrder}
                    disabled={cart.length === 0 || ordering}
                    className="rounded bg-gray-900 px-3 py-1.5 text-white enabled:cursor-pointer disabled:opacity-40 focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gray-900"
                >
                    {ordering ? 'Đang đặt…' : 'Đặt vé'}
                </button>
            </div>
        </AppLayout>
    );
}
