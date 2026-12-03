// View (V). Inertia: Rust gửi props, React render — không tự viết API + fetch.
interface Seat {
    id: number;
    label: string;
    row: string;
    number: number;
}

export default function Index({ seats }: { seats: Seat[] }) {
    return (
        <main className="mx-auto max-w-xl p-6 text-[#1b1b18]">
            <h1 className="mb-4 text-xl font-semibold">Seatly</h1>
            <div className="mb-4 rounded bg-gray-100 py-1 text-center text-xs tracking-[.2em]">MÀN HÌNH</div>
            {seats.length === 0 ? (
                <p className="text-sm text-gray-500">Chưa có ghế. Chạy `laravel db:seed`.</p>
            ) : (
                <div className="grid grid-cols-10 gap-1.5">
                    {seats.map((seat) => (
                        <div key={seat.id} className="rounded-md border border-gray-400 py-2.5 text-center text-xs">
                            {seat.label}
                        </div>
                    ))}
                </div>
            )}
        </main>
    );
}
