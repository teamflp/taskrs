//! Tests d'intégration de `taskrs-core` : n'utilisent que l'API publique du
//! crate, exactement comme le ferait `taskrs-api` ou `taskrs-cli`.

use taskrs_core::{GestionnaireTaches, TacheError};

#[test]
fn un_scenario_complet_d_utilisation() {
    let mut gestionnaire = GestionnaireTaches::new();

    let id1 = gestionnaire.ajouter("Lire le chapitre Tokio", 4).unwrap();
    let id2 = gestionnaire
        .ajouter("Relire le chapitre Ownership", 2)
        .unwrap();

    assert_eq!(gestionnaire.nombre_de_taches(), 2);
    assert_eq!(gestionnaire.en_cours().len(), 2);

    gestionnaire.terminer(id1).unwrap();

    assert_eq!(gestionnaire.en_cours().len(), 1);
    assert!(gestionnaire.obtenir(id1).unwrap().terminee);
    assert!(!gestionnaire.obtenir(id2).unwrap().terminee);
}

#[test]
fn les_erreurs_de_validation_sont_precises() {
    let mut gestionnaire = GestionnaireTaches::new();

    assert_eq!(gestionnaire.ajouter("", 3), Err(TacheError::TitreVide));
    assert_eq!(
        gestionnaire.ajouter("Une tâche", 42),
        Err(TacheError::PrioriteInvalide(42))
    );
    assert_eq!(
        gestionnaire.terminer(12345),
        Err(TacheError::Introuvable(12345))
    );
}
