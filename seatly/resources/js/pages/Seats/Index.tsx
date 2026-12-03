// View (V). Inertia: Rust gửi props, React render — không tự viết API + fetch.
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

export default function Index({ seats }: { seats: Seat[] }) {
    return (
        <main className="mx-auto max-w-xl p-6 text-[#1b1b18]">
            <h1 className="mb-4 text-xl font-semibold">Seatly</h1>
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
                        <div
                            key={seat.id}
                            title={`${seat.label} — ${STATUS[seat.status].label}`}
                            className={`rounded-md border py-2.5 text-center text-xs ${STATUS[seat.status].className}`}
                        >
                            {seat.label}
                        </div>
                    ))}
                </div>
            )}
        </main>
    );
}
