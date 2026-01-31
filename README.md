Simple solution to the Tower of Hanoi problem in Rust.

Adapt the `NUM_DISKS` constant in [src/main.rs](src/main.rs) to change the number of disks.
You can also define a non-standard starting configuration by changing the calls to `game.push_disk` in [src/main.rs](src/main.rs),
e.g. by replacing the call to `default_init` by one to `random_init`.

Run the program with `cargo run` to see the steps required to solve the puzzle printed to the console.

Sample output for `NUM_DISKS = 4`:

```
Initial Towers: [[4, 3, 2, 1], [], []]
Moving disk 1 from tower 0 to tower 1
Moving disk 2 from tower 0 to tower 2
Moving disk 1 from tower 1 to tower 2
Moving disk 3 from tower 0 to tower 1
Moving disk 1 from tower 2 to tower 0
Moving disk 2 from tower 2 to tower 1
Moving disk 1 from tower 0 to tower 1
Moving disk 4 from tower 0 to tower 2
Moving disk 1 from tower 1 to tower 2
Moving disk 2 from tower 1 to tower 0
Moving disk 1 from tower 2 to tower 0
Moving disk 3 from tower 1 to tower 2
Moving disk 1 from tower 0 to tower 1
Moving disk 2 from tower 0 to tower 2
Moving disk 1 from tower 1 to tower 2
Final Towers: [[], [], [4, 3, 2, 1]]
Total steps taken: 15
```
