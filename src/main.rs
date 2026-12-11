#[derive(Debug)]
struct SatProblem {
    variables: usize,
    clauses: Vec<Clause>,
}

#[derive(Debug)]
struct SatResult {
    found_solution: bool,
    attemps: usize,
    solution: Vec<bool>,
}

impl SatResult {
    fn new(size: usize) -> SatResult {
        let mut res = SatResult {
            found_solution: false,
            attemps: 0,
            solution: Vec::with_capacity(size),
        };
        for _ in 0..size {
            res.solution.push(false);
        }
        res
    }
}

impl SatProblem {
    fn new() -> SatProblem {
        SatProblem {
            variables: 0,
            clauses: Vec::new(),
        }
    }

    fn solved(&self, result: &SatResult) -> bool {
        let sol = &result.solution;
        for clause in &self.clauses {
            let mut b = false;
            for var in &clause.variables {
                let neg = *var < 0;
                if sol[(*var).abs() as usize - 1] ^ neg {
                    b = true;
                    break;
                }
            }
            if !b {
                return false;
            }
        }
        true
    }

    // O(2^N) solution
    fn solve(&self) -> SatResult {
        let mut result = SatResult::new(self.variables);
        let len = result.solution.len();
        let mut attemps = 0;
        let max_attemps = (1 << len) - 1;
        while !self.solved(&result) && (attemps < max_attemps) {
            let mut i = 0;
            while i < len {
                result.solution[i] = !result.solution[i];
                if result.solution[i] {
                    break;
                }
                i += 1;
            }
            attemps += 1;
        }
        result.attemps = attemps;
        result.found_solution = attemps != max_attemps;
        result
    }

    fn from_dimacs_source(source: &str) -> SatProblem {
        let mut problem = SatProblem::new();
        let chars: Vec<char> = source.chars().collect();
        let mut i = 0;
        let len = chars.len();
        let mut header_parsed = false;
        while i < len {
            if chars[i] == 'o' {
                while i < len && chars[i] != '\n' {
                    i += 1;
                }
                i += 1;
                continue;
            }
            if chars[i] == 'p' {
                assert!(!header_parsed);
                // TODO: check if the structure is "p cnf <x> <y>"
                i += 6;
                let mut variables = 0;
                while i < len && chars[i].is_numeric() {
                    variables *= 10;
                    variables += chars[i].to_digit(10).unwrap();
                    i += 1;
                }
                i += 1;
                let mut clauses = 0;
                while i < len && chars[i].is_numeric() {
                    clauses *= 10;
                    clauses += chars[i].to_digit(10).unwrap();
                    i += 1;
                }
                // problem.clauses.resize(clauses as usize, Clause::new());
                problem.variables = variables as usize;
                header_parsed = true;
                i += 1;
                continue;
            }
            // Parse clause
            let mut clause = Clause::new();
            while i < len {
                let sign = if chars[i] == '-' { -1 } else { 1 };
                if sign == -1 {
                    i += 1;
                }
                let mut num: i32 = 0;
                while i < len && chars[i].is_numeric() {
                    num *= 10;
                    num += chars[i].to_digit(10).unwrap() as i32;
                    i += 1;
                }
                if num == 0 {
                    break;
                }
                num *= sign;
                clause.variables.push(num);
                i += 1;
            }
            problem.clauses.push(clause);
            i += 1;
        }
        problem
    }
}

#[derive(Debug)]
struct Clause {
    variables: Vec<i32>,
}

impl Clause {
    fn new() -> Clause {
        Clause {
            variables: Vec::new(),
        }
    }
}

fn main() {
    let source = "p cnf 4 3
1 3 -4 0
4 0
2 -3 0
";
    let problem = SatProblem::from_dimacs_source(source);
    println!("Source: {}", source);
    println!("{:?}", problem);
    let result = problem.solve();
    println!("{:?}", result);
}
