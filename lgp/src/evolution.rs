use rand::{Rng, RngExt};

use crate::mutation::mutate_trame;

// fonction qui reçoit les meilleurs programmes et fabrique une nouvelle population à partir d'eux
pub fn new_population<R: Rng>(
    best_programs: &[u64],
    size: usize,
    prob_flip: f64,
    rng: &mut R,
) -> Vec<u64> {
    if best_programs.is_empty() {
        return Vec::new();
    }

    // sans muter
    let mut new_population: Vec<u64> = best_programs.iter().copied().take(size).collect();

    // on complète pour remplir avec des muter
    while new_population.len() < size {
        let parent = best_programs[rng.random_range(0..best_programs.len())];
        new_population.push(mutate_trame(parent, prob_flip, rng));
    }
    new_population
}

#[cfg(test)]
mod tests {
    use super::*;
    use env::pcgrng::PCGRng;

    #[test]
    fn test_size_and_best() {
        let mut rng = PCGRng::seed(1);
        let popu = new_population(&[13, 258, 901], 8, 0.01, &mut rng);
        //vérifie que on a bien une population de taille 8
        assert_eq!(popu.len(), 8);
        assert_eq!(&popu[..3], &[13, 258, 901]);
    }

    #[test]
    fn test_without_mut() {
        let mut rng = PCGRng::seed(1);
        let surv = [37, 512, 987, 7000];
        let popu = new_population(&surv, 30, 0.0, &mut rng);
        assert_eq!(popu.len(), 30);

        for p in &popu {
            assert!(surv.contains(p));
        }
    }

    #[test]
    fn test_full_mutation() {
        let mut rng = PCGRng::seed(1);
        let parent: u64 = 1345;
        let popu = new_population(&[parent], 4, 1.0, &mut rng);
        let kid = parent ^ ((1u64 << 60) - 1);

        assert_eq!(popu, vec![parent, kid, kid, kid]);
    }

    #[test]
    fn test_same_seed_same_result() {
        let mut rng_a = PCGRng::seed(1);
        let mut rng_b = PCGRng::seed(1);
        let surv = [6, 77, 888];
        let popu_a = new_population(&surv, 15, 0.2, &mut rng_a);
        let popu_b = new_population(&surv, 15, 0.2, &mut rng_b);

        assert_eq!(popu_a, popu_b);
    }

    #[test]
    fn test_no_survivor() {
        let mut rng = PCGRng::seed(1);
        assert!(new_population(&[], 13, 0.3, &mut rng).is_empty());
    }
}
