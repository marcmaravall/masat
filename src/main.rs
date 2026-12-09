#[derive(Debug)]
struct SatProblem {
    variables: usize,
    clauses: Vec<Clause>,
}

impl SatProblem {
    fn new() -> SatProblem {
        SatProblem {
            variables: 0,
            clauses: Vec::new(),
        }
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
    let source = "p cnf 3 2
1 -2 3 0
-1 2 0";
    let problem = SatProblem::from_dimacs_source(source);
    println!("Source: {}", source);
    println!("{:?}", problem);
}
