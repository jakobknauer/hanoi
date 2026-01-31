use std::collections::VecDeque;

mod hanoi;

const NUM_DISKS: usize = 4;

fn main() {
    let mut game = hanoi::Hanoi::new();

    // Initialize the game with all disks on tower 0
    default_init(&mut game, NUM_DISKS);
    // random_init(&mut game, NUM_DISKS);

    println!("Initial Towers: {:?}", game.get_towers());

    // Define the goals: move all disks to tower 2
    let mut goals = VecDeque::new();
    for disk in (1..=NUM_DISKS).rev() {
        goals.push_back(Goal { disk, target_tower: 2 });
    }

    let mut steps = 0;

    while let Some(goal) = goals.front() {
        // Find the current tower and position of the target disk
        let (current_tower, disk_position_from_top) = game.get_tower_and_position_from_top(goal.disk);

        // If the disk is already in the target tower, remove the goal and continue
        if goal.target_tower == current_tower {
            goals.pop_front();
            continue;
        }

        // If there are disks above the target disk, create sub-goals to move them out of the way
        // Note:
        // 1. We leave the current goal in place to be handled after the sub-goals.
        // 2. We add the sub-goals to the front of the deque in reverse order, so the topmost disk
        //    is handled first.
        if disk_position_from_top != 0 {
            let aux_tower = get_auxiliary_tower(current_tower, goal.target_tower);
            let current_tower = game.get_tower(current_tower);

            for &disk in current_tower[current_tower.len() - disk_position_from_top..]
                .iter()
                .rev()
            {
                goals.push_front(Goal {
                    disk,
                    target_tower: aux_tower,
                });
            }

            continue;
        }

        // If there are smaller disks on the target tower, create sub-goals to move them out of the
        // way.
        // Note:
        // 1. We leave the current goal in place to be handled after the sub-goals.
        // 2. We add the sub-goals to the front of the deque in reverse order, so the topmost disk
        //    is handled first.
        // 3. This step is not necessary in the optimal solution to the standard Tower of Hanoi
        //    problem, but it could be relevant in non-standard starting configurations.
        if game
            .get_tower(goal.target_tower)
            .last()
            .is_some_and(|&top_disk| top_disk < goal.disk)
        {
            let aux_tower = get_auxiliary_tower(current_tower, goal.target_tower);

            let target_tower = game.get_tower(goal.target_tower);
            let n_obstructing_disks = target_tower.iter().rev().take_while(|&&d| d < goal.disk).count();

            for &disk in target_tower[target_tower.len() - n_obstructing_disks..].iter().rev() {
                goals.push_front(Goal {
                    disk,
                    target_tower: aux_tower,
                });
            }

            continue;
        }

        // Move the disk to the target tower
        println!(
            "Moving disk {} from tower {} to tower {}",
            goal.disk, current_tower, goal.target_tower
        );
        game.move_disk(current_tower, goal.target_tower);
        goals.pop_front();
        steps += 1;
    }

    println!("Final Towers: {:?}", game.get_towers());
    println!("Total steps taken: {}", steps);
}

struct Goal {
    disk: usize,
    target_tower: usize,
}

fn get_auxiliary_tower(from: usize, to: usize) -> usize {
    match (from, to) {
        (0, 1) | (1, 0) => 2,
        (0, 2) | (2, 0) => 1,
        (1, 2) | (2, 1) => 0,
        _ => panic!("Invalid tower indices"),
    }
}

#[allow(unused)]
fn default_init(game: &mut hanoi::Hanoi, num_disks: usize) {
    for disk in (1..=num_disks).rev() {
        game.push_disk(0, disk);
    }
}

#[allow(unused)]
fn random_init(game: &mut hanoi::Hanoi, num_disks: usize) {
    use rand::seq::IteratorRandom;

    let mut rng = rand::rng();

    for disk in (1..=num_disks).rev() {
        let tower = (0..3).choose(&mut rng).unwrap();
        game.push_disk(tower, disk);
    }
}
