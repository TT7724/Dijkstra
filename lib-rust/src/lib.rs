use std::cmp::Reverse;
use std::collections::BinaryHeap;

const INF: i32 = i32::MAX/2;

#[derive(Clone, Copy)]
struct Cell{
        cost: i32,      // coût pour ENTRER dans la case (ne change jamais)
        dist: i32,      // meilleur coût total connu depuis le départ (change)
        prev: i32,      // indice de la case d'où l'on vient, -1 si aucune (change)
        visited: bool   // montre si la case à été visité
}
#[unsafe(no_mangle)]
pub extern "C" fn ping() -> i32 { 1}

pub struct Dijkstra {
        size: [i32; 2],
        start: [i32; 2],
        end :[i32; 2],
        walls : Vec<(i32, i32, i32)>
}

impl Dijkstra{
        fn new(size: &[i32], start: &[i32], end: &[i32], walls: &[i32], costs: &[i32]) -> Self{

                let mut list_wall_count = Vec::new();
                for i in 0..costs.len() {
                        list_wall_count.push((walls[i*2], walls[i*2+1], costs[i]));
                }
                let size_arr:[i32; 2] = [size[0], size[1]];
                let start_arr: [i32; 2] = [start[0], start[1]];
                let end_arr = [end[0], end[1]];

                Self{size : size_arr, start : start_arr, end : end_arr, walls : list_wall_count}
        }

        fn solve(&self) -> Vec<(i32, i32)> {
                let w = self.size[0];
                let h = self.size[1];

                let idx = |x: i32, y: i32| -> usize{(y * w + x) as usize};

                let mut grid = vec![Cell {cost: 1, dist: INF, prev: -1, visited: false}; (w * h) as usize];

                for &(x, y, c) in &self.walls {
                        grid[idx(x, y)].cost = c;
                }

                let start = idx(self.start[0], self.start[1]);
                let end = idx(self.end[0], self.end[1]);
                grid[start].dist = 0;

                //let mut heap = BinaryHeap::new();
                //heap.push(Reverse((0, start)));

                loop{
                        let mut current: Option<usize> = None;
                        let mut best = INF;
                        for i in 0..grid.len(){
                                if !grid[i].visited && grid[i].dist < best{
                                        best = grid[i].dist;
                                        current = Some(i);
                                }
                        }

                        let current = match current{
                                Some(c) => c,
                                None => break
                        };

                        grid[current].visited = true;
                        if current == end{
                                break;
                        }

                        let cx = current as i32 % w;
                        let cy = current as i32 / w;
                        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)]{
                                let nx = dx + cx;
                                let ny = dy + cy;

                                if nx < 0 || ny < 0 || nx >=w || ny >= h{
                                        continue;
                                }

                                let next = idx(nx, ny);

                                if grid[next].visited{
                                        continue;
                                }

                                let new_dist = best + grid[next].cost;
                                if new_dist < grid[next].dist{
                                        grid[next].dist = new_dist;
                                        grid[next].prev = current as i32;
                                }
                        }
                }


                let mut path = Vec::new();
                if grid[end].dist == INF {
                        return path;
                }

                let mut cur = end as i32;
                while cur != -1 {
                        let c = cur as usize;
                        path.push((c as i32 % w, c as i32 / w ));
                        cur = grid[c].prev;
                }
                path.reverse();
                path
        }



}

#[unsafe (no_mangle)]
pub extern "C" fn run_dijkstra(ptr: *const Dijkstra, out_len : *mut usize) -> *mut i32{
        if ptr.is_null() || out_len.is_null(){
                return std::ptr::null_mut();
        }

        let dij = unsafe{ &*ptr};
        let path = dij.solve();

        let mut flat : Vec<i32> = Vec::with_capacity(path.len()*2);
        for (x, y) in path{
                flat.push(x);
                flat.push(y); 
        }

        let mut boxed = flat.into_boxed_slice();
        unsafe { *out_len = boxed.len(); }
        let raw = boxed.as_mut_ptr();
        std::mem::forget(boxed);
        raw
}


#[unsafe (no_mangle)]
pub extern "C" fn convertion_tableau(size_p : *const i32, start_p : *const i32, end_p : *const i32, liste_wall_p: *const i32, count_wall_p : *const i32, len_wall: usize) -> *mut Dijkstra{


        let size = unsafe { std::slice::from_raw_parts(size_p, 2) };
        let start = unsafe{ std::slice::from_raw_parts(start_p, 2) };
        let end = unsafe{ std::slice::from_raw_parts(end_p, 2) };

        let list_wall_count = unsafe{ std::slice::from_raw_parts(liste_wall_p, len_wall*2) };
        let count_wall = unsafe{ std::slice::from_raw_parts(count_wall_p, len_wall) };

        let dij = Dijkstra::new(size, start, end, list_wall_count, count_wall);
        Box::into_raw(Box::new(dij))
}


#[unsafe(no_mangle)]
pub extern "C" fn free_dijkstra(ptr: *mut Dijkstra){
        if ptr.is_null() {
                return;
        }

        unsafe {
                let _ = Box::from_raw(ptr);
        }
}

#[unsafe(no_mangle)]
pub extern "C" fn free_path(ptr: *mut i32, len: usize) {
        if ptr.is_null() {
                return;
        }
        unsafe {
                let _ = Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len));
        }
}



#[cfg(test)]
mod tests {
        use super::*;

        #[test]
        fn grille_3x3_sans_mur() {
                let d = Dijkstra { size: [3, 3], start: [0, 0], end: [2, 2], walls: vec![] };
                let path = d.solve();
                assert_eq!(path.len(), 5); // 4 déplacements = 5 cases
                assert_eq!(path[0], (0, 0));
                assert_eq!(path[4], (2, 2));
        }

        #[test]
        fn contourne_un_mur_cher() {
                // grille 3x2, un mur à coût 100 en (1,0) sur la ligne directe
                let d = Dijkstra { size: [3, 2], start: [0, 0], end: [2, 0], walls: vec![(1, 0, 100)] };
                let path = d.solve();
                assert_eq!(path, vec![(0, 0), (0, 1), (1, 1), (2, 1), (2, 0)]);
        }
}