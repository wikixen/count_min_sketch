use std::hash::{DefaultHasher, Hash, Hasher};

struct CountMinSketch {
    cols: usize, 
    rows: usize,
    matrix: Vec<Vec<usize>>,
    hash_seeds: Vec<u64>
}

impl CountMinSketch {
    fn new(cols: usize, rows: usize) -> Self{
        let hash_seeds = (0..rows).map(|i| i as u64 * 8_378_239).collect();
        CountMinSketch { 
            cols, 
            rows, 
            matrix: vec![vec![0; cols]; rows], 
            hash_seeds 
        }
    }

    fn hash(&self, item: &str, rows: usize) -> usize{
        let mut hasher = DefaultHasher::new();
        self.hash_seeds[rows].hash(&mut hasher);
        item.hash(&mut hasher);
        (hasher.finish() as usize) % self.cols
    }

    fn insert(&mut self, item: &str) {
        for i in 0..self.rows{
            let col = self.hash(item, i); 
            self.matrix[i][col] += 1;
        }
    }

    fn count(&mut self, item: &str) {
        let mut min_val= usize::MAX;
        for i in 0..self.rows {
            let col = self.hash(item, i);
            min_val = min_val.min(self.matrix[i][col]);
        }
        println!("{}", min_val);
    }

    fn _clear(&mut self) {
        for i in 0..self.rows {
            for j in 0..self.cols{
                self.matrix[i][j] = 0;
            }
        }
    }
}

fn main() {
    let test_case = vec!["24.156.99.202", "172.217.22.14", "64.104.78.227", "24.156.99.202"];

    let cols = 4;
    let rows = 3;
    let mut test = CountMinSketch::new(cols, rows);

    for case in &test_case {
        test.insert(case);
    }

    for i in 0..test.rows {
        for j in 0..test.cols{
            print!("{} ", test.matrix[i][j]);
        }
        println!();
    }
    println!();
    
    // test.clear();
    
    // for i in 0..test.rows {
    //     for j in 0..test.cols{
    //         print!("{} ", test.matrix[i][j]);
    //     }
    //     println!();
    // }
    // println!();

    test.count("24.156.99.202");
}
