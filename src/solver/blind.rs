use std::println;

use crate::{cube::{Cube, algs::{Algorithm, Twist}, cubie::{Corner, CornerId, CornerOrientation, CornerOrigin, Edge, EdgeId, EdgeOrigin}}, solver::kociemba::GroupInfo};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Speffz {
    A, B, C, D, E, F, G, H, I, J, K, L, M, N, O, P, Q, R, S, T, U, V, W, X
}

impl std::fmt::Display for Speffz {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use Speffz::*;
        write!(f, "{}", match self {
            A => 'A', B => 'B', C => 'C', D => 'D', E => 'E', F => 'F', G => 'G', H => 'H', I => 'I', J => 'J', K => 'K', L => 'L', M => 'M', N => 'N', O => 'O', P => 'P', Q => 'Q', R => 'R', S => 'S', T => 'T', U => 'U', V => 'V', W => 'W', X => 'X'
        })
    }
}

#[derive(PartialEq, Eq, Debug)]
pub struct BlindSequence {
    pub letters: Vec<Speffz>,
}

impl BlindSequence {
    pub fn new(letters: Vec<Speffz>) -> Self {
        Self { letters }
    }
}

impl std::fmt::Display for BlindSequence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut add_space = 2;
        for l in &self.letters {
            if add_space == 0 {
                add_space = 2;
                write!(f, " ")?;
            }
            write!(f, "{}", l)?;
            add_space -= 1;
        }
        Ok(())
    }
}



// fn generate_edge_group_info_check(initial_cube: &Cube, swap_pos: EdgePos) -> impl Fn(&Cube) -> bool + '_ {
//     move |cube| {
//         cube.corners[CornerPos::UBR.idx()] == initial_cube.corners[CornerPos::UBR.idx()]
//         && cube.corners[CornerPos::UFR.idx()] == initial_cube.corners[CornerPos::UFR.idx()]
//         && cube.edges[EdgePos::UR.idx()] == initial_cube.edges[EdgePos::UR.idx()]
//         && cube.edges[EdgePos::UL.idx()] == initial_cube.edges[swap_pos.idx()]
//     }
// }

// pub fn solver(cube: &mut Cube) -> Algorithm {
//     let buffer = cube.corners[CornerPos::UBL.idx()];

//     let mut alg = group_solver(cube, &GroupInfo { check: is_g1, heuristic: g1_heuristic, moveset: Twist::ALL_TWISTS.to_vec() });

//     Algorithm { twists: vec![] }
// }


/// Finds the sequence of Speffz letters to solve the edges of `cube` with the [Old Pochmann Method](https://www.youtube.com/watch?v=ZZ41gWvltT8).
pub fn find_blind_edge_solution(cube: &Cube) -> BlindSequence {
    let mut edge_buffer_origin = EdgeOrigin::UR;

    let mut current = cube.edges[edge_buffer_origin.idx()];

    let mut edges_checked = [false; 12];
    edges_checked[edge_buffer_origin.idx()] = true;
    edges_checked[current.id.origin().idx()] = true; // Is this line unneccesary?

    for (i, edge) in cube.edges.iter().enumerate() {
        if !edge.flipped && edge.id.origin().idx() == i {
            edges_checked[i] = true;
        }
    }

    let mut secondary_face_sticker = false;

    let mut speffz_letters = vec![];
    'outer: loop {
        'inner: {
            if current.id.origin() == edge_buffer_origin { // If the current edge is the one supposed to be where the buffer is when solved
                // We find a new piece as a 'buffer'
                for (i, edge_checked) in edges_checked.iter_mut().enumerate() {
                    if !*edge_checked {
                        current = cube.edges[i];
                        edge_buffer_origin = current.id.origin();
                        
                        // Pushes the letter to the piece that starts the new cycle, an Edge is initialized to get access to the speffz_letter method
                        // Flipped is set to false arbritarily, and secondary_face_sticker is also reset
                        secondary_face_sticker = false;
                        speffz_letters.push(Edge {id: EdgeId::EDGE_IDS[i], flipped: false}.speffz_letter(secondary_face_sticker));

                        break 'inner;
                    }
                }
                break 'outer;
            }
        }
        
        // Adds the speffz letter to where the current piece is supposed to go, and marks where the piece is going as checked
        speffz_letters.push(current.speffz_letter(secondary_face_sticker));
        edges_checked[current.id.origin().idx()] = true;

        // Determines which sticker should be looked at for next piece
        secondary_face_sticker = secondary_face_sticker != current.flipped;

        // Sets the current edge piece to the destination location
        current = cube.edges[current.id.origin().idx()];
    }

    BlindSequence { letters: speffz_letters }
}


/// Finds the sequence of Speffz letters to solve the corners of `cube` with the [Old Pochmann Method](https://www.youtube.com/watch?v=ZZ41gWvltT8).
pub fn find_blind_corner_solution(cube: &Cube) -> BlindSequence {
    let mut corner_buffer_origin = CornerOrigin::UBL;

    let mut current = cube.corners[corner_buffer_origin.idx()];

    let mut corners_checked = [false; 8];
    corners_checked[corner_buffer_origin.idx()] = true;
    corners_checked[current.id.origin().idx()] = true;  // Is this line unneccesary?

    for (i, corner) in cube.corners.iter().enumerate() {
        if corner.orientation == CornerOrientation::Zero && corner.id.origin().idx() == i {
            corners_checked[i] = true;
        }
    }

    let mut face_sticker = CornerOrientation::One;

    let mut speffz_letters = vec![];
    'outer: loop {
        'inner: {
            if current.id.origin() == corner_buffer_origin { // If the current edge is the one supposed to be where the buffer is when solved
                // We find a new piece as a 'buffer'
                for (i, corner_checked) in corners_checked.iter_mut().enumerate() {
                    if !*corner_checked {
                        current = cube.corners[i];
                        corner_buffer_origin = current.id.origin();
                        
                        // Pushes the letter to the piece that starts the new cycle, an Edge is initialized to get access to the speffz_letter method
                        // Flipped is set to false arbritarily, and secondary_face_sticker is also reset
                        face_sticker = CornerOrientation::Zero;
                        speffz_letters.push(Corner {id: CornerId::CORNER_IDS[i], orientation: CornerOrientation::Zero }.speffz_letter(face_sticker));

                        break 'inner;
                    }
                }
                break 'outer;
            }
        }
        
        // Adds the speffz letter to where the current piece is supposed to go, and marks where the piece is going as checked
        speffz_letters.push(current.speffz_letter(face_sticker));
        corners_checked[current.id.origin().idx()] = true;

        // Determines which sticker should be looked at for next piece
        face_sticker = face_sticker - current.orientation;

        // Sets the current edge piece to the destination location
        current = cube.corners[current.id.origin().idx()];
    }

    BlindSequence { letters: speffz_letters }
}