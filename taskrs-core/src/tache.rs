//! Représentation d'une tâche et de ses règles de validation.

use thiserror::Error;

/// Erreurs pouvant survenir lors de la création ou de la manipulation d'une [`Tache`].
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum TacheError {
    #[error("le titre d'une tâche ne peut pas être vide")]
    TitreVide,

    #[error("priorité invalide : {0} (doit être entre 1 et 5)")]
    PrioriteInvalide(u8),

    #[error("tâche introuvable (id {0})")]
    Introuvable(u32),
}

/// Une tâche du gestionnaire, avec un titre, une priorité et un état.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tache {
    pub id: u32,
    pub titre: String,
    pub priorite: u8,
    pub terminee: bool,
}

impl Tache {
    /// Vérifie qu'un titre et une priorité respectent les règles de `taskrs`
    /// (titre non vide, priorité entre 1 et 5), sans construire de `Tache`.
    ///
    /// Réutilisée à la fois par [`Tache::new`] et par `taskrs-api`, pour
    /// appliquer exactement les mêmes règles de validation côté API.
    pub fn valider(titre: &str, priorite: u8) -> Result<(), TacheError> {
        if titre.trim().is_empty() {
            return Err(TacheError::TitreVide);
        }
        if !(1..=5).contains(&priorite) {
            return Err(TacheError::PrioriteInvalide(priorite));
        }
        Ok(())
    }

    /// Crée une nouvelle tâche non terminée, en validant titre et priorité.
    pub fn new(id: u32, titre: &str, priorite: u8) -> Result<Tache, TacheError> {
        Self::valider(titre, priorite)?;
        Ok(Tache {
            id,
            titre: titre.trim().to_string(),
            priorite,
            terminee: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creer_une_tache_valide_reussit() {
        let tache = Tache::new(1, "Écrire les tests", 3).unwrap();
        assert_eq!(tache.id, 1);
        assert_eq!(tache.titre, "Écrire les tests");
        assert_eq!(tache.priorite, 3);
        assert!(!tache.terminee);
    }

    #[test]
    fn creer_avec_un_titre_vide_echoue() {
        assert_eq!(Tache::new(1, "   ", 3), Err(TacheError::TitreVide));
    }

    #[test]
    fn creer_avec_une_priorite_invalide_echoue() {
        assert_eq!(
            Tache::new(1, "Une tâche", 9),
            Err(TacheError::PrioriteInvalide(9))
        );
    }

    #[test]
    fn le_titre_est_elague() {
        let tache = Tache::new(1, "  Espaces autour  ", 2).unwrap();
        assert_eq!(tache.titre, "Espaces autour");
    }
}
