/// Inverse indépendamment chaque bit utile (0 à 59) de la trame selon la
/// probabilité fournie. Les bits 60 à 63 restent inchangés.
use rand::{Rng, RngExt};

pub fn mutate_trame(trame: u64, prob_flip: f64, rng: &mut impl Rng) -> u64 {
    let mut mutated_trame = trame;
    if prob_flip <= 0.0 {
        return mutated_trame; // Pas de mutation
    } else if prob_flip >= 1.0 {
        return mutated_trame ^ 0x0FFFFFFFFFFFFFFF; // Inverse tous les bits utiles (0 à 59)
    }

    for i in 0..60 {
        // On ne touche pas aux 4 bits de poids fort (60..63)
        if rng.random_bool(prob_flip) {
            mutated_trame ^= 1u64 << i; // Inverse le bit i
        }
    }
    mutated_trame
}

#[cfg(test)]
mod tests {
    use super::*;
    use env::pcgrng::PCGRng;

    // Test 1 : p = 0 : le résultat est égal à la trame d'entrée.
    #[test]
    fn test_mutate_trame_no_mutation() {
        let trame: u64 = 0x123456789ABCDEF0;
        let prob_flip = 0.0;
        let mut rng: PCGRng = PCGRng::seed(42);
        let mutated = mutate_trame(trame, prob_flip, &mut rng);
        assert_eq!(mutated, trame);
    }

    // Test 2 : p = 1, avec une trame dont les bits 60 à 63 valent 1 :
    // le résultat vaut trame ^ masque.
    #[test]
    fn test_mutate_trame_full_mutation() {
        let trame: u64 = 0xF23456789ABCDEF0; // bits 60..63 = 1111
        let prob_flip = 1.0;
        let mut rng: PCGRng = PCGRng::seed(42);
        let mutated = mutate_trame(trame, prob_flip, &mut rng);
        assert_eq!(mutated, trame ^ 0x0FFFFFFFFFFFFFFF); // Inverse tous les bits utiles (0 à 59)
    }

    // Test 3 : Deux générateurs initialisés avec la même graine produisent le même résultat
    // avec p = 0.5, différent de la trame d'origine.
    #[test]
    fn test_mutate_trame_partial_mutation() {
        let trame: u64 = 0x123456789ABCDEF0;
        let prob_flip = 0.5;
        let mut rng1: PCGRng = PCGRng::seed(42);
        let mut rng2: PCGRng = PCGRng::seed(42);
        let mutated1 = mutate_trame(trame, prob_flip, &mut rng1);
        let mutated2 = mutate_trame(trame, prob_flip, &mut rng2);
        assert_eq!(mutated1, mutated2);
        assert_ne!(mutated1, trame);
    }

    // Test 4 : vérifie que la mutation ne modifie jamais les 4 bits hauts (60 à 63).
    #[test]
    fn test_mutate_trame_msb_unchanged() {
        let trame: u64 = 0xF23456789ABCDEF0; // bits 60..63 = 1111
        let prob_flip = 0.5;
        let mut rng: PCGRng = PCGRng::seed(42);
        let mutated = mutate_trame(trame, prob_flip, &mut rng);
        assert_eq!(mutated >> 60, 0xF); // Vérifie que les bits 60..63 sont inchangés
    }
}
