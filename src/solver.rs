use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::process::exit;
use std::time::Instant;
use array2d::Array2D;

type SolveError = String;

static VERBOSE: bool = false;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SolveState {
    Empty,      // Undecided
    Marked,     // Filled in
    Unmarked,   // Cannot be filled in
}

pub struct Solver {
    pub size: usize,
    pub columns: Vec<Vec<usize>>,
    pub rows: Vec<Vec<usize>>,
}

impl From<File> for Solver {
    // Parses the input file, which contains the size of the grid, followed by the column and row constraints.
    #[allow(dead_code)]
    fn from(file: File) -> Self {
        let mut reader = BufReader::new(file);
        let mut line: String = String::new();
        reader.read_line(&mut line).unwrap_or_else(|_| {
            eprintln!("Failed to read the input file");
            exit(1);
        });

        let size: usize = line.trim().parse().unwrap_or_else(|_| {
            eprintln!("Failed to parse the size of the grid");
            exit(1);
        });

        let mut columns: Vec<Vec<usize>> = Vec::with_capacity(size);
        let mut rows: Vec<Vec<usize>> = Vec::with_capacity(size);

        // Parse column constraints
        for _ in 0..size {
            line.clear();
            reader.read_line(&mut line).unwrap_or_else(|_| {
                eprintln!("Failed to read the grid from the input file");
                exit(1);
            });

            columns.push(line.trim().split_whitespace().map(|s| s.parse().unwrap_or_else(|_| {
                eprintln!("Failed to parse the grid from the input file");
                exit(1);
            })).collect());
        }
        reader.read_line(&mut line).unwrap_or_else(|_| {
            eprintln!("Failed to read the grid from the input file");
            exit(1);
        });

        // Parse row constraints
        for _ in 0..size {
            line.clear();
            reader.read_line(&mut line).unwrap_or_else(|_| {
                eprintln!("Failed to read the grid from the input file");
                exit(1);
            });

            rows.push(line.trim().split_whitespace().map(|s| s.parse().unwrap_or_else(|_| {
                eprintln!("Failed to parse the grid from the input file");
                exit(1);
            })).collect());
        }

        Solver {size, columns, rows}
    }
}

impl Solver {
    #[allow(dead_code)]
    pub fn new(size: usize, columns: Vec<Vec<usize>>, rows: Vec<Vec<usize>>) -> Self {
        Self { size, columns, rows }
    }

    #[allow(dead_code)]
    pub fn solve(&mut self) -> Result<Array2D<SolveState>, SolveError> {
        if !self.validate() {
            return Err("Invalid puzzle configuration".into());
        }

        println!("Starting solve for size {}", self.size);

        let start_t = Instant::now();

        let mut grid = Array2D::filled_with(SolveState::Empty, self.size, self.size);
        let mut q: VecDeque<(usize, bool)> = VecDeque::new();    // (index, is_column)
        let mut row_changed: Vec<bool> = vec![true; self.size];
        let mut column_changed: Vec<bool> = vec![true; self.size];

        // Perform DP on the row/column
        let solve_helper= |grid: &mut Array2D<SolveState>, index: usize, is_column: bool| {
            let constraint = if is_column {
                &self.columns[index]
            } else {
                &self.rows[index]
            };
            let grid_placements: Vec<SolveState> = if is_column {
                grid.column_iter(index).unwrap().copied().collect()
            } else {
                grid.row_iter(index).unwrap().copied().collect()
            };

            let mut dp: Vec<Vec<i64>> = vec![vec![0; constraint.len() + 1]; self.size + 2];    // [grid index][constraint index]
            dp[0][0] = 1;
            // Stores back edges corresponding to DP transitions
            let mut back_ref: Vec<Vec<Vec<(usize, usize,)>>> = vec![vec![Vec::new(); constraint.len() + 1]; self.size + 2];

            // Use two-pointer to find valid placements for pieces
            let can_place: Vec<Vec<bool>> = (0..constraint.len()).map(|i| { // [constraint index][grid index]
                let mut can_i_place: Vec<bool> = vec![false; self.size + 1];
                let mut right = 0;
                for left in 0..self.size {
                    right = std::cmp::max(left, right);
                    while right < self.size && right - left < constraint[i] && grid_placements[right] != SolveState::Unmarked {
                        right += 1;
                    }
                    if right - left == constraint[i] && (right == self.size || grid_placements[right] != SolveState::Marked) {
                        can_i_place[left] = true;
                    }
                }

                can_i_place
            }).collect();

            if VERBOSE {
                println!("Constraint: {:?}, Can Place: {:?}", constraint, can_place);
                println!("Current grid: {:?}", grid_placements);
            }

            for grid_index in 0..=self.size {
                let grid_val = if grid_index < self.size {
                    grid_placements[grid_index]
                } else {
                    SolveState::Unmarked
                };

                for constraint_index in 0..=constraint.len() {
                    if dp[grid_index][constraint_index] == 0 {
                        continue;
                    }

                    if grid_val != SolveState::Marked {
                        dp[grid_index + 1][constraint_index] += dp[grid_index][constraint_index];
                        back_ref[grid_index + 1][constraint_index].push((grid_index, constraint_index));
                    }

                    if constraint_index < constraint.len() && can_place[constraint_index][grid_index] {
                        let next_index = grid_index + constraint[constraint_index] + 1;
                        dp[next_index][constraint_index + 1] += dp[grid_index][constraint_index];
                        back_ref[next_index][constraint_index + 1].push((grid_index, constraint_index));
                    }
                }

                if VERBOSE {
                    println!("DP for index {}: {:?}", grid_index, dp[grid_index]);
                }
            }
            if VERBOSE {
                println!("DP for index {}: {:?}", self.size + 1, dp[self.size + 1]);
            }

            let total_ways = dp[self.size + 1][constraint.len()];
            if total_ways == 0 {
                return Err(format!("No valid placements for {} {}", if is_column {"column"} else {"row"}, index));
            }

            // Back propagate to update the grid, keep track of unmarked/fully marked
            let mut back_cnt: Array2D<i64> = Array2D::filled_with(0, self.size + 2, constraint.len() + 1);
            let mut pq = BinaryHeap::new();
            pq.push((self.size + 1, constraint.len()));
            back_cnt[(self.size + 1, constraint.len())] = 1;
            let mut pref_sum: Vec<i64> = vec![0; self.size + 1];

            while pq.len() > 0 {
                let (grid_index, constraint_index) = pq.pop().unwrap();
                for (prev_grid_index, prev_constraint_index) in &back_ref[grid_index][constraint_index] {
                    // Continue search
                    if back_cnt[(*prev_grid_index, *prev_constraint_index)] == 0 {
                        pq.push((*prev_grid_index, *prev_constraint_index));
                    }
                    else {
                        // println!("Possibly ignoring {}", dp[*prev_grid_index][*prev_constraint_index]);
                    }
                    
                    // TODO fix issue with prefix sum counting
                    back_cnt[(*prev_grid_index, *prev_constraint_index)] += back_cnt[(grid_index, constraint_index)];
                    
                    // Update prefix sum
                    if *prev_constraint_index != constraint_index {
                        let cnt: i64 = dp[*prev_grid_index][*prev_constraint_index] * back_cnt[(*prev_grid_index, *prev_constraint_index)];
                        // Filled from [prev_grid_index, grid_index - 1)
                        if VERBOSE {
                            println!("Incrementing [{}, {}) by {} for {} {} <- {} {}", prev_grid_index, grid_index, cnt, prev_grid_index, prev_constraint_index, grid_index, constraint_index);
                        }
                        pref_sum[*prev_grid_index] += cnt;
                        pref_sum[grid_index - 1] -= cnt;
                    }
                }
            }

            // Accumulate prefix sum
            for i in 1..=self.size {
                pref_sum[i] += pref_sum[i - 1];
            }
            if VERBOSE {
                println!("Prefix Sum: {:?}", pref_sum);
            }

            let mut changed_indices: Vec<usize> = Vec::new();
            for i in 0..self.size {
                let mut new_state = grid_placements[i];
                if pref_sum[i] == 0 {
                    new_state = SolveState::Unmarked;
                }
                else if pref_sum[i] == total_ways {
                    new_state = SolveState::Marked;
                }
                
                if new_state != SolveState::Empty && new_state != grid_placements[i] {
                    if grid_placements[i] != SolveState::Empty {
                        return Err(format!("Conflict at {} {}, existing: {:?}, new: {:?}", if is_column {"column"} else {"row"}, i, grid_placements[i], new_state));
                    }

                    changed_indices.push(i);
                    if is_column {
                        grid.set(i, index, new_state).unwrap();
                        if VERBOSE {
                            println!("Updated column {}, row {} to {:?}", index, i, new_state);
                        }
                    }
                    else {
                        grid.set(index, i, new_state).unwrap();
                        if VERBOSE {
                            println!("Updated row {}, column {} to {:?}", index, i, new_state);
                        }
                    }
                }
            }

            if VERBOSE {
                println!("Changed indices: {:?}", changed_indices);
            }

            Ok(changed_indices)
        };

        // grid.set(0, 0, SolveState::Marked).unwrap();
        // solve_helper(&mut grid, 0, true);
        // solve_helper(&mut grid, 2, true)?;
        // return Ok(grid);

        // Initialize the queue with all rows and columns
        for i in 0..self.size {
            q.push_back((i, true));
            q.push_back((i, false));
            // row_changed and column_changed already initialized to true
        }
        // Loop until no more changes can be made
        while q.len() > 0 {
            let (index, is_column) = q.pop_front().unwrap();
            if is_column {
                column_changed[index] = false;
            }
            else {
                row_changed[index] = false;
            }

            for i in solve_helper(&mut grid, index, is_column)? {
                if is_column {
                    if !row_changed[i] {
                        row_changed[i] = true;
                        q.push_back((i, false));
                    }
                }
                else {
                    if !column_changed[i] {
                        column_changed[i] = true;
                        q.push_back((i, true));
                    }
                }
            }
            
        }

        println!("Final Grid:");
        Self::print_grid(&grid);

        // Confirm board is solved
        for i in 0..self.size {
            for j in 0..self.size {
                if grid[(i, j)] == SolveState::Empty {
                    return Err(format!("Board is unsolved with no more simple moves left"));
                }
            }
        }

        let end_t = Instant::now();
        println!("Solved in {} ms", (end_t - start_t).as_millis());

        Ok(grid)
    }


    // Helper functions

    #[allow(dead_code)]
    pub fn print_grid(grid: &Array2D<SolveState>) {
        for i in 0..grid.num_rows() {
            if i % 5 == 0 && i > 0 {
                println!("{}", (0..(grid.num_columns()/5)).map(|_| "-".repeat(9)).collect::<Vec<String>>().join("-+-"));
            }
            for j in 0..grid.num_columns() {
                if j > 0 {
                    print!(" ");
                    if j % 5 == 0 {
                        print!("| ");
                    }
                }
                let c = match grid[(i, j)] {
                    SolveState::Empty => ' ',
                    SolveState::Marked => '#',
                    SolveState::Unmarked => '.',
                };
                print!("{}", c);
            }
            println!();
        }
    }

    #[allow(dead_code)]
    pub fn validate(&self) -> bool {
        if self.columns.len() != self.size || self.rows.len() != self.size {
            return false;
        }
        
        for i in 0..self.size {
            if self.columns[i].len() == 0 || self.columns[i].iter().sum::<usize>() + self.columns[i].len() > self.size + 1 {
                return false;
            }
            if self.rows[i].len() == 0 || self.rows[i].iter().sum::<usize>() + self.rows[i].len() > self.size + 1 {
                return false;
            }
        }

        true
    }

    // Debug functions

    #[allow(dead_code)]
    pub fn count_total(size: usize) -> HashMap<Vec<usize>, usize> {
        let mut freq: HashMap<Vec<usize>, usize> = HashMap::new();
        let mut current: Vec<usize> = Vec::new();
        Self::count_total_helper(0, size, &mut current, &mut freq);
        return freq;
    }
    #[allow(dead_code)]
    fn count_total_helper(index: usize, size: usize, current: &mut Vec<usize>, freq: &mut HashMap<Vec<usize>, usize>) {
        if index > size * 2 {
            exit(1);
        }
        if index == size + 1 {
            if current.len() > 0 {
                freq.entry(current.clone()).and_modify(|e| *e += 1).or_insert(1);
            }
            return;
        }

        Self::count_total_helper(index + 1, size, current, freq);
        for i in 1..=size {
            if index + i > size {
                break;
            }
            current.push(i);
            Self::count_total_helper(index + i + 1, size, current, freq);
            current.pop();
        }
    }

    #[allow(dead_code)]
    fn debug_count() {
        for i in 1..=4 {
            println!("Size: {}", i * 5);
            let freq = Solver::count_total(i * 5);
            let mut freq_vec: Vec<(&Vec<usize>, &usize)> = Vec::from_iter(freq.iter());
            freq_vec.sort_by(|a, b| b.1.cmp(&a.1));

            let mut cnt = 0;
            let mut sum = 0;
            for (_k, v) in freq_vec.iter() {
                cnt += 1;
                sum += *v;
                if cnt < 10 {
                    // println!("{:?}: {}", _k, v);
                }
            }

            println!("Total: {}, Unique: {}", sum, freq_vec.len());
        }
    }
}
