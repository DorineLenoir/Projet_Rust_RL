/// Sélectionne les individus de la population en fonction de leur fitness.
///
/// # Arguments
/// * `population` - Une référence à un vecteur de tuples contenant les individus (u64) et leur fitness (f64).
/// * `survie` - La proportion d'individus survivants à sélectionner.
pub fn selection_main(population: &[(u64, f64)], survie: f64) -> Vec<u64> {
    if population.is_empty() {
        return Vec::new(); // Retourne un vecteur vide si la population est vide
    }

    if survie < 0.0 || survie > 1.0 || survie.is_nan() {
        panic!("La proportion de survie doit être comprise entre 0.0 et 1.0");
    }

    let mut selected_individuals: Vec<u64> = Vec::new(); // Vecteur pour stocker les individus sélectionnés

    // calcul du nombre d'individus à sélectionner en fonction de la probabilité donnée
    let mut nb_survivants = ((population.len() as f64 * survie).ceil()) as usize;
    if nb_survivants == 0 {
        nb_survivants = 1;
    } //met qu moins 1 si nb_survivants=0
    // voir ce que l'on fait si on a 0, à mettre au point ensembel

    // on trie les individus par fitness croissante pour sélectionner les meilleurs
    let mut sorted_population = population.to_vec();
    selection_sort(&mut sorted_population);

    for &(individual, _) in sorted_population.iter() {
        // parcourt
        if selected_individuals.len() >= nb_survivants {
            break; // si on a atteint le nombre max de survivants alors on stoppe la sélection
        }
        selected_individuals.push(individual);
    }

    selected_individuals
}

/// Trie la population par fitness décroissante
/// # Arguments
/// * `population` - Une référence mutable à un vecteur de tuples contenant les individus (u64) et leur fitness (f32).
fn selection_sort(population: &mut [(u64, f64)]) {
    let n = population.len();
    for i in 0..n {
        // on met le meilleur individu à la position i
        let mut best_index = i;
        for j in (i + 1)..n {
            if population[j].1 > population[best_index].1 {
                best_index = j;
            }
        }
        population[i..=best_index].rotate_right(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Teste la fonction de sélection principale avec une population vide
    #[test]
    fn test_selection_main_vide() {
        let pop: Vec<(u64, f64)> = Vec::new();
        let selected = selection_main(&pop, 0.5);
        assert_eq!(selected, Vec::new());
    }

    // Teste la fonction de sélection principale avec une population non vide
    #[test]
    fn test_selection_main_non_vide() {
        let pop = vec![(1, 10.0), (2, 50.0), (3, 30.0), (4, 20.0)];
        let selected = selection_main(&pop, 0.5);
        assert_eq!(selected, vec![2, 3]);
    }

    // Teste la fonction de tri
    #[test]
    fn test_selection_sort() {
        let mut pop = vec![(1, 10.0), (2, 50.0), (3, 30.0), (4, 20.0)];
        selection_sort(&mut pop);
        let ordre: Vec<u64> = pop.iter().map(|p| p.0).collect();
        assert_eq!(ordre, vec![2, 3, 4, 1]);
    }

    #[test]
    fn test_selection_sort_egalite() {
        let mut pop = vec![(1, 10.0), (2, 10.0), (3, 30.0), (4, 20.0)];
        selection_sort(&mut pop);
        let ordre: Vec<u64> = pop.iter().map(|p| p.0).collect();
        assert_eq!(ordre, vec![3, 4, 1, 2]);
    }

    //test de la fonction de sélection principale avec une proportion de survie de 0
    #[test]
    fn test_selection_main_survie_zero() {
        let pop = vec![(1, 10.0), (2, 50.0), (3, 30.0), (4, 20.0)];
        let selected = selection_main(&pop, 0.0);
        assert_eq!(selected.len(), 1); // devrait sélectionner au moins un individu 
    }

    // Exemple du sujet : récompenses [1, 20, 100, 10], p = 0.5
    #[test]
    fn test_exemple_du_sujet() {
        let pop = vec![(11, 1.0), (22, 20.0), (33, 100.0), (44, 10.0)];
        assert_eq!(selection_main(&pop, 0.5), vec![33, 22]);
    }

    // Nombre impair : 3 * 0.5 = 1.5, arrondi vers le haut = 2
    #[test]
    fn test_nombre_impair_arrondi_haut() {
        let pop = vec![(1, 1.0), (2, 3.0), (3, 2.0)];
        assert_eq!(selection_main(&pop, 0.5), vec![2, 3]);
    }

    // Petite population : un seul individu est gardé même avec une petite proportion
    #[test]
    fn test_petite_population() {
        assert_eq!(selection_main(&[(7, 3.0)], 0.1), vec![7]);
    }

    // survie = 1.0 garde tout, trié du meilleur au pire
    #[test]
    fn test_survie_un() {
        let pop = vec![(1, 1.0), (2, 3.0), (3, 2.0)];
        assert_eq!(selection_main(&pop, 1.0), vec![2, 3, 1]);
    }

    // Égalités : les 2 meilleurs sont bien pris, jamais le dernier
    #[test]
    fn test_selection_main_egalites() {
        let pop = vec![(1, 5.0), (2, 5.0), (3, 5.0), (4, 1.0)];
        let res = selection_main(&pop, 0.5);
        assert_eq!(res.len(), 2);
        assert!(!res.contains(&4));
    }

    #[test]
    #[should_panic]
    fn test_survie_trop_grande() {
        selection_main(&[(1, 1.0)], 1.5);
    }

    #[test]
    #[should_panic]
    fn test_survie_nan() {
        selection_main(&[(1, 1.0)], f64::NAN);
    }
}
