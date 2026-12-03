// View (V). Inertia: Rust gửi props, React render — không tự viết API + fetch.
import { router, usePage } from '@inertiajs/react';

type SeatStatus = 'free' | 'held' | 'booked';

interface Seat {
    id: number;
    label: string;
    row: string;
    number: number;
    status: SeatStatus;
}

// Record<SeatStatus, ...>: thiếu 1 trạng thái là TS báo lỗi (giống `match` đủ case của Rust).
const STATUS: Record<SeatStatus, { label: string; className: string }> = {
    free: { label: 'Trống', className: 'border-gray-400 bg-white' },
    held: { label: 'Đang giữ', className: 'border-amber-500 bg-amber-400 text-[#1b1b18]' },
    booked: { label: 'Đã đặt', className: 'border-red-600 bg-red-600 text-white' },
};

// Ghế trống → POST (đặt), ghế đã đặt → DELETE (gỡ). Handler redirect back → trang tự nhận props mới.
// ≈ fetch POST/DELETE rồi refetch danh sách, nhưng không phải tự viết.
function toggle(seat: Seat) {
    const url = `/seats/${seat.id}/booking`;
    if (seat.status === 'booked') {
        router.delete(url, { preserveScroll: true });
    } else {
        router.post(url, {}, { preserveScroll: true });
    }
}

export default function Index({ seats }: { seats: Seat[] }) {
    const { toast, error } = usePage().flash;

    return (
        <main className="mx-auto max-w-xl p-6 text-[#1b1b18]">
            <h1 className="mb-4 text-xl font-semibold">Seatly</h1>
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
                <p className="text-sm text-gray-500">Chưa có ghế. Chạy `laravel db:seed`.</p>
            ) : (
                <div className="grid grid-cols-10 gap-1.5">
                    {seats.map((seat) => (
                        <button
                            key={seat.id}
                            type="button"
                            onClick={() => toggle(seat)}
                            disabled={seat.status === 'held'}
                            aria-label={`${seat.label} — ${STATUS[seat.status].label}`}
                            title={`${seat.label} — ${STATUS[seat.status].label}`}
                            className={`rounded-md border py-2.5 text-center text-xs enabled:cursor-pointer enabled:hover:border-gray-900 disabled:cursor-not-allowed focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-gray-900 ${STATUS[seat.status].className}`}
                        >
                            {seat.label}
                        </button>
                    ))}
                </div>
            )}
        </main>
    );
}
