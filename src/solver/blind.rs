use std::vec;

use crate::{cube::{Cube, algs::{Algorithm, Twist}, cubie::{CornerPos, EdgePos}}, solver::kociemba::GroupInfo};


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