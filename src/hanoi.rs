pub struct Hanoi {
    towers: [Vec<usize>; 3],
}

impl Hanoi {
    pub fn new() -> Self {
        Hanoi {
            towers: [Vec::new(), Vec::new(), Vec::new()],
        }
    }

    pub fn push_disk(&mut self, tower: usize, disk: usize) {
        let valid_push = match self.towers[tower].last() {
            Some(&top_disk) => disk < top_disk,
            None => true,
        };
        if !valid_push {
            panic!("Invalid push: cannot place larger disk on top of smaller disk");
        }
        self.towers[tower].push(disk);
    }

    pub fn move_disk(&mut self, from: usize, to: usize) {
        let disk = self.towers[from].pop().expect("No disk to move");

        let valid_move = match self.towers[to].last() {
            Some(&top_disk) => disk < top_disk,
            None => true,
        };

        if !valid_move {
            panic!("Invalid move: cannot place larger disk on top of smaller disk");
        }

        self.towers[to].push(disk);
    }

    pub fn get_tower(&self, tower: usize) -> &[usize] {
        &self.towers[tower]
    }

    pub fn get_towers(&self) -> [&[usize]; 3] {
        [&self.towers[0], &self.towers[1], &self.towers[2]]
    }

    pub fn get_tower_and_position_from_top(&self, disk: usize) -> (usize, usize) {
        for (i, tower) in self.towers.iter().enumerate() {
            if let Some(pos) = tower.iter().rev().position(|&d| d == disk) {
                return (i, pos);
            }
        }
        panic!("Disk not found in any tower");
    }
}
