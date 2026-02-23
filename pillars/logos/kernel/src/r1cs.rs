//! Minimal Rank-1 Constraint System wrapper.

/// A sparse linear combination represented as `(variable_index, coefficient)` terms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinearCombination {
    pub terms: Vec<(usize, i128)>,
}

impl LinearCombination {
    pub fn new(terms: Vec<(usize, i128)>) -> Self {
        Self { terms }
    }

    fn eval(&self, assignment: &[i128]) -> i128 {
        self.terms
            .iter()
            .map(|(idx, coeff)| assignment[*idx] * coeff)
            .sum()
    }
}

/// One R1CS equation of the form `<A, x> * <B, x> = <C, x>`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct R1csConstraint {
    pub a: LinearCombination,
    pub b: LinearCombination,
    pub c: LinearCombination,
}

/// In-memory R1CS instance for preflight checks and circuit-shape validation.
#[derive(Debug, Clone, Default)]
pub struct R1csInstance {
    constraints: Vec<R1csConstraint>,
}

impl R1csInstance {
    pub fn new(constraints: Vec<R1csConstraint>) -> Self {
        Self { constraints }
    }

    pub fn add_constraint(&mut self, constraint: R1csConstraint) {
        self.constraints.push(constraint);
    }

    pub fn len(&self) -> usize {
        self.constraints.len()
    }

    pub fn is_satisfied(&self, assignment: &[i128]) -> bool {
        self.constraints.iter().all(|constraint| {
            let left = constraint.a.eval(assignment);
            let right = constraint.b.eval(assignment);
            let out = constraint.c.eval(assignment);
            left * right == out
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_multiplier_constraint() {
        // x0=1 const, x1=a=3, x2=b=5, x3=c=15
        let assignment = [1, 3, 5, 15];

        // a * b = c
        let constraint = R1csConstraint {
            a: LinearCombination::new(vec![(1, 1)]),
            b: LinearCombination::new(vec![(2, 1)]),
            c: LinearCombination::new(vec![(3, 1)]),
        };

        let instance = R1csInstance::new(vec![constraint]);
        assert!(instance.is_satisfied(&assignment));
    }
}
