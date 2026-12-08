use std::todo;

use crate::solver::blind::Speffz;


/// Creates a idx method for an enum which just returns `self as usize`.
macro_rules! index_enum {
    ($name:ident) => {
        impl $name {
            #[inline(always)]
            pub const fn idx(self) -> usize {
                self as usize
            }
        }
    };
}



#[derive(PartialEq, Eq, Copy, Clone)]
pub enum Color {
    White,
    Orange,
    Green,
    Red,
    Blue,
    Yellow,
}

impl Color {
    pub fn to_char(&self) -> char {
        match self {
            Color::White => 'W',
            Color::Orange => 'O',
            Color::Green => 'G',
            Color::Red => 'R',
            Color::Blue => 'B',
            Color::Yellow => 'Y',
        }
    }
}

// Important: If the ordering of the edges are changed, then the look up table for the heuristic will not work.
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum EdgeOrigin {
    UB, UR, UF, UL, BL, BR, FR, FL, DF, DR, DB, DL
}

index_enum!(EdgeOrigin);

/// Enum for specifying a edge piece by its two colors.
/// Important: If the ordering of the edges are changed, then the look up table for the heuristic will not work.
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum EdgeId {
    WB, WR, WG, WO, BO, BR, GR, GO, YG, YR, YB, YO
}

impl EdgeId {
    pub const EDGE_IDS: [EdgeId; 12] = [EdgeId::WB, EdgeId::WR, EdgeId::WG, EdgeId::WO, EdgeId::BO, EdgeId::BR, EdgeId::GR, EdgeId::GO, EdgeId::YG, EdgeId::YR, EdgeId::YB, EdgeId::YO];
    pub fn origin(&self) -> EdgeOrigin {
        use EdgeId::*;
        match self {
            WB => EdgeOrigin::UB,
            WR => EdgeOrigin::UR,
            WG => EdgeOrigin::UF,
            WO => EdgeOrigin::UL,
            BO => EdgeOrigin::BL,
            BR => EdgeOrigin::BR,
            GR => EdgeOrigin::FR,
            GO => EdgeOrigin::FL,
            YG => EdgeOrigin::DF,
            YR => EdgeOrigin::DR,
            YB => EdgeOrigin::DB,
            YO => EdgeOrigin::DL,
        }
    }
    pub fn colors(&self) -> (Color, Color) {
        use Color::*;
        use EdgeId::*;
        match self {
            WB => (White, Blue),
            WR => (White, Red),
            WG => (White, Green),
            WO => (White, Orange),
            BO => (Blue, Orange),
            BR => (Blue, Red),
            GR => (Green, Red),
            GO => (Green, Orange),
            YG => (Yellow, Green),
            YR => (Yellow, Red),
            YB => (Yellow, Blue),
            YO => (Yellow, Orange),
        }
    }
}

// Important: If the ordering of the corners are changed, then the look up table for the heuristic will not work.
#[derive(Copy, Clone, Eq, PartialEq)]
pub enum CornerOrigin {
    UBL, UBR, UFR, UFL, DFL, DFR, DBR, DBL
}
index_enum!(CornerOrigin);

// Important: If the ordering of the corners are changed, then the look up table for the heuristic will not work.
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum CornerId {
    WBO, WBR, WGR, WGO, YGO, YGR, YBR, YBO
}


impl CornerId {
    pub const CORNER_IDS: [CornerId; 8] = [CornerId::WBO, CornerId::WBR, CornerId::WGR, CornerId::WGO, CornerId::YGO, CornerId::YGR, CornerId::YBR, CornerId::YBO];
    pub fn origin(&self) -> CornerOrigin {
        use CornerId::*;
        match self {
            WBO => CornerOrigin::UBL,
            WBR => CornerOrigin::UBR,
            WGR => CornerOrigin::UFR,
            WGO => CornerOrigin::UFL,
            YGO => CornerOrigin::DFL,
            YGR => CornerOrigin::DFR,
            YBR => CornerOrigin::DBR,
            YBO => CornerOrigin::DBL,
        }
    }
    /// Returns colors starting from white / yellow and going clockwise
    pub fn colors(&self) -> (Color, Color, Color) {
        use Color::*;
        use CornerId::*;
        match self {
            WBO => (White, Orange, Blue),
            WBR => (White, Blue, Red),
            WGR => (White, Red, Green),
            WGO => (White, Green, Orange),
            YGO => (Yellow, Orange, Green),
            YGR => (Yellow, Green, Red),
            YBR => (Yellow, Red, Blue),
            YBO => (Yellow, Blue, Orange),
        }
    }
} 

#[derive(Copy, Clone, PartialEq, Eq)]
pub struct Edge {
    pub id: EdgeId,
    pub flipped: bool,
}

impl Edge {
    pub fn flip(&mut self) {
        self.flipped = !self.flipped;
    }

    /// Returns the [Speffz](https://www.speedsolving.com/wiki/index.php/Speffz) lettering for the piece.
    /// `secondary_face_sticker` refers to wanting the sticker of the piece that is not on the white / yellow face of the cube, or if the edge piece is not the equator layer then the sticker not facing the green / blue face.
    pub fn speffz_letter(&self, secondary_face_sticker: bool) -> Speffz {
        use EdgeId::*;
        use Speffz::*;
        let primary_color = self.flipped == secondary_face_sticker;
        if primary_color {
            match self.id {
                WB => A,
                WR => B,
                WG => C,
                WO => D,
                BO => R,
                BR => T,
                GR => J,
                GO => L,
                YG => U,
                YR => V,
                YB => W,
                YO => X,
            }
        }
        else {
            match self.id {
                WB => Q,
                WR => M,
                WG => I,
                WO => E,
                BO => H,
                BR => N,
                GR => P,
                GO => F,
                YG => K,
                YR => O,
                YB => S,
                YO => G,
            }
        }
    }
}


/// Corner orientation is based on the white or yellow face being on top / bottom, one being a clockwise twist from that, two being 2 clockwise twists or one counterclockwise
#[derive(Copy, Clone, PartialEq, Eq)]
pub enum CornerOrientation {
    Zero = 0,
    One = 1,
    Two = 2,
}

impl CornerOrientation {
    fn from_u8(u: u8) -> Self {
        match u % 3 {
            0 => Self::Zero,
            1 => Self::One,
            2 => Self::Two,
            _ => unreachable!(),
        }
    }
}

impl std::ops::Add for CornerOrientation {
    type Output = CornerOrientation;
    fn add(self, rhs: Self) -> Self::Output {
        Self::from_u8(self as u8 + rhs as u8)
    }
}

impl std::ops::Sub for CornerOrientation {
    type Output = CornerOrientation;
    fn sub(self, rhs: Self) -> Self::Output {
        Self::from_u8((self as u8 + 3) - rhs as u8)
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub struct Corner {
    pub id: CornerId,
    pub orientation: CornerOrientation,
}

impl Corner {
    /// Returns the [Speffz](https://www.speedsolving.com/wiki/index.php/Speffz) lettering for the piece.
    /// 
    /// `face_sticker` refers to which sticker is wanted:
    /// `CornerOrientation::Zero` refers to the sticker on the white / yellow face,
    /// `CornerOrientation::One` is the sticker clockwise from white / yellow,
    /// and `CornerOrientation::Two` is counter-clockwise from the white / yellow face.
    pub fn speffz_letter(&self, face_sticker: CornerOrientation) -> Speffz {
        use CornerId::*;
        use Speffz::*;
        let relative_orientation = face_sticker - self.orientation;
        match relative_orientation {
            CornerOrientation::Zero => {
                match self.id {
                    WBO => A,
                    WBR => B,
                    WGR => C,
                    WGO => D,
                    YGO => U,
                    YGR => V,
                    YBR => W,
                    YBO => X,
                }
            }
            CornerOrientation::One => {
                match self.id {
                    WBO => E,
                    WBR => Q,
                    WGR => M,
                    WGO => I,
                    YGO => G,
                    YGR => K,
                    YBR => O,
                    YBO => S,
                }
            }
            CornerOrientation::Two => {
                match self.id {
                    WBO => R,
                    WBR => N,
                    WGR => J,
                    WGO => F,
                    YGO => L,
                    YGR => P,
                    YBR => T,
                    YBO => H,
                }
            }
        }
    }
}

impl Corner {
    pub fn twist_clockwise(&mut self) {
        self.orientation = match self.orientation {
            CornerOrientation::Zero => CornerOrientation::One,
            CornerOrientation::One => CornerOrientation::Two,
            CornerOrientation::Two => CornerOrientation::Zero,
        }
    }

    pub fn twist_counterclockwise(&mut self) {
        self.orientation = match self.orientation {
            CornerOrientation::Zero => CornerOrientation::Two,
            CornerOrientation::One => CornerOrientation::Zero,
            CornerOrientation::Two => CornerOrientation::One,
        }
    }
}