// Một nguồn sự thật cho model: api serialize, web deserialize CÙNG một kiểu.
// Đổi field ở đây → cả api lẫn web lỗi compile cho tới khi sửa xong (≈ shared types trong TS monorepo,
// nhưng TS không chặn được JSON runtime lệch; ở đây serde chặn).
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum SeatStatus {
    Free,
    Held, // đang có người giữ chờ thanh toán (Day 10 có timeout thật)
    Booked,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Seat {
    pub id: String,
    pub row: char,
    pub col: u8,
    pub status: SeatStatus,
}

// Body lỗi: {"code":"seat_held","message":"..."}. api tạo ra, web đọc vào.
#[derive(Serialize, Deserialize, Debug, PartialEq)]
pub struct ApiError {
    pub code: String,
    pub message: String,
}

impl Seat {
    /// Lưới 5×10. C5, C6 đang Held để thấy màu.
    pub fn grid() -> Vec<Seat> {
        ('A'..='E')
            .flat_map(|row| {
                (1..=10).map(move |col| Seat {
                    id: format!("{row}{col}"),
                    row,
                    col,
                    status: match (row, col) {
                        ('C', 5 | 6) => SeatStatus::Held,
                        _ => SeatStatus::Free,
                    },
                })
            })
            .collect()
    }

    /// Đặt ghế: chỉ Free → Booked.
    pub fn book(&mut self) -> Result<(), SeatStatus> {
        match self.status {
            SeatStatus::Free => {
                self.status = SeatStatus::Booked;
                Ok(())
            }
            other => Err(other),
        }
    }

    /// Gỡ đặt: chỉ Booked → Free.
    pub fn cancel(&mut self) -> Result<(), SeatStatus> {
        match self.status {
            SeatStatus::Booked => {
                self.status = SeatStatus::Free;
                Ok(())
            }
            other => Err(other),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_is_5x10() {
        let seats = Seat::grid();
        assert_eq!(seats.len(), 50);
        assert_eq!(seats[0].id, "A1");
        assert_eq!(seats[49].id, "E10");
    }

    #[test]
    fn book_and_cancel() {
        let mut seat = Seat::grid().remove(0);
        assert_eq!(seat.book(), Ok(()));
        assert_eq!(seat.book(), Err(SeatStatus::Booked));
        assert_eq!(seat.cancel(), Ok(()));
        assert_eq!(seat.cancel(), Err(SeatStatus::Free));
    }

    #[test]
    fn held_seat_cannot_be_booked() {
        let mut seat = Seat::grid().into_iter().find(|s| s.id == "C5").unwrap();
        assert_eq!(seat.book(), Err(SeatStatus::Held));
    }

    // Serialize rồi Deserialize lại phải ra y hệt → api và web chắc chắn hiểu nhau.
    #[test]
    fn json_round_trip() {
        let seat = Seat::grid().remove(0);
        let json = serde_json::to_string(&seat).unwrap();
        assert_eq!(json, r#"{"id":"A1","row":"A","col":1,"status":"free"}"#);
        assert_eq!(serde_json::from_str::<Seat>(&json).unwrap(), seat);
    }
}
