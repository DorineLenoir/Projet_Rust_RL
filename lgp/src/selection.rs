pub fn selection_main(population: &[(u64, f64)], survie: f64) -> Vec<u64> {
    if population.is_empty() {
        return Vec::new();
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

fn selection_sort(population: &mut [(u64, f64)]) {
    let n = population.len();
    for i in 0..n {
        // on met le meilleur individu à la position i
        let mut best_index = i;
        for j in (i + 1)..n {
            if management_nan(population[j].1) > management_nan(population[best_index].1) {
                best_index = j;
            }
        }
        population[i..=best_index].rotate_right(1);
    }
}

fn management_nan(f: f64) -> f64 {
    if f.is_nan() { f64::NEG_INFINITY } else { f }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_selection_main_vide() {
        let pop: Vec<(u64, f64)> = Vec::new();
        let selected = selection_main(&pop, 0.5);
        assert_eq!(selected, Vec::new());
    }


    #[test]
    fn test_selection_main_non_vide() {
        let pop = vec![(1, 10.0), (2, 50.0), (3, 30.0), (4, 20.0)];
        let selected = selection_main(&pop, 0.5);
        assert_eq!(selected, vec![2, 3]);
    }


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


    #[test]
    fn test_selection_main_survie_zero() {
        let pop = vec![(1, 10.0), (2, 50.0), (3, 30.0), (4, 20.0)];
        let selected = selection_main(&pop, 0.0);
        assert_eq!(selected.len(), 1); // devrait sélectionner au moins un individu
    }


    #[test]
    fn test_exemple_du_sujet() {
        let pop = vec![(11, 1.0), (22, 20.0), (33, 100.0), (44, 10.0)];
        assert_eq!(selection_main(&pop, 0.5), vec![33, 22]);
    }

    #[test]
    fn test_nombre_impair_arrondi_haut() {
        let pop = vec![(1, 1.0), (2, 3.0), (3, 2.0)];
        assert_eq!(selection_main(&pop, 0.5), vec![2, 3]);
    }


    #[test]
    fn test_petite_population() {
        assert_eq!(selection_main(&[(7, 3.0)], 0.1), vec![7]);
    }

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
