use std::println;

use crate::{cube::{Cube, algs::{Algorithm, Twist}, cubie::{CornerOrigin, EdgeId, EdgeOrigin}}, solver::kociemba::GroupInfo};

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

pub fn find_blind_solution(cube: &Cube) -> BlindSequence {
    let mut edge_buffer_origin = EdgeOrigin::UR;

    let mut current = cube.edges[edge_buffer_origin.idx()];

    let mut edges_checked = [false; 12];
    edges_checked[edge_buffer_origin.idx()] = true;
    edges_checked[current.id.origin().idx()] = true;

    for (i, edge) in cube.edges.iter().enumerate() {
        if !edge.flipped && edge.id.origin().idx() == i {
            edges_checked[i] = true;
        }
    }

    let mut secondary_sticker = current.flipped;

    let mut speffz_letters = vec![];
    'outer: loop {
        'inner: {
            if current.id.origin() == edge_buffer_origin { // If the current edge is the one supposed to be where the buffer is when solved
                // We find a new piece as a 'buffer'
                for (i, edge_checked) in edges_checked.iter_mut().enumerate() {
                    if !*edge_checked {
                        current = cube.edges[i];
                        edge_buffer_origin = current.id.origin();
                        break 'inner;
                    }
                }
                break 'outer;
            }
        }
    
        speffz_letters.push(current.speffz_letter(secondary_sticker));
        current = cube.edges[current.id.origin().idx()];
        edges_checked[current.id.origin().idx()] = true;
        secondary_sticker = secondary_sticker != current.flipped;
    }

    BlindSequence { letters: speffz_letters }
}