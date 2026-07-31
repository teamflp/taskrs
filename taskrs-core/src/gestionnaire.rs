//! Le gestionnaire de tâches : la collection en mémoire et ses opérations.

use crate::tache::{Tache, TacheError};

/// Gère une collection de [`Tache`] en mémoire, avec attribution automatique
/// des identifiants.
#[derive(Debug, Default)]
pub struct GestionnaireTaches {
    taches: Vec<Tache>,
    prochain_id: u32,
}

impl GestionnaireTaches {
    pub fn new() -> Self {
        GestionnaireTaches {
            taches: Vec::new(),
            prochain_id: 1,
        }
    }

    /// Ajoute une nouvelle tâche et renvoie son identifiant.
    pub fn ajouter(&mut self, titre: &str, priorite: u8) -> Result<u32, TacheError> {
        let tache = Tache::new(self.prochain_id, titre, priorite)?;
        let id = tache.id;
        self.taches.push(tache);
        self.prochain_id += 1;
        Ok(id)
    }

    /// Marque une tâche comme terminée.
    pub fn terminer(&mut self, id: u32) -> Result<(), TacheError> {
        match self.taches.iter_mut().find(|t| t.id == id) {
            Some(tache) => {
                tache.terminee = true;
                Ok(())
            }
            None => Err(TacheError::Introuvable(id)),
        }
    }

    pub fn obtenir(&self, id: u32) -> Option<&Tache> {
        self.taches.iter().find(|t| t.id == id)
    }

    pub fn toutes(&self) -> &[Tache] {
        &self.taches
    }

    pub fn en_cours(&self) -> Vec<&Tache> {
        self.taches.iter().filter(|t| !t.terminee).collect()
    }

    pub fn nombre_de_taches(&self) -> usize {
        self.taches.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ajouter_une_tache_valide_reussit() {
        let mut gestionnaire = GestionnaireTaches::new();
        let id = gestionnaire.ajouter("Écrire les tests", 3).unwrap();
        assert_eq!(id, 1);
        assert_eq!(gestionnaire.nombre_de_taches(), 1);
    }

    #[test]
    fn ajouter_un_titre_vide_echoue() {
        let mut gestionnaire = GestionnaireTaches::new();
        assert!(gestionnaire.ajouter("   ", 3).is_err());
    }

    #[test]
    fn ajouter_une_priorite_invalide_echoue() {
        let mut gestionnaire = GestionnaireTaches::new();
        assert_eq!(
            gestionnaire.ajouter("Une tâche", 0),
            Err(TacheError::PrioriteInvalide(0))
        );
    }

    #[test]
    fn terminer_une_tache_existante_reussit() {
        let mut gestionnaire = GestionnaireTaches::new();
        let id = gestionnaire.ajouter("Une tâche", 3).unwrap();
        assert!(gestionnaire.terminer(id).is_ok());
        assert!(gestionnaire.obtenir(id).unwrap().terminee);
    }

    #[test]
    fn terminer_une_tache_inexistante_echoue() {
        let mut gestionnaire = GestionnaireTaches::new();
        assert_eq!(
            gestionnaire.terminer(999),
            Err(TacheError::Introuvable(999))
        );
    }

    #[test]
    fn en_cours_ne_renvoie_que_les_taches_non_terminees() {
        let mut gestionnaire = GestionnaireTaches::new();
        let id1 = gestionnaire.ajouter("Tâche 1", 3).unwrap();
        gestionnaire.ajouter("Tâche 2", 2).unwrap();
        gestionnaire.terminer(id1).unwrap();

        assert_eq!(gestionnaire.en_cours().len(), 1);
    }

    #[test]
    fn les_identifiants_sont_attribues_dans_l_ordre() {
        let mut gestionnaire = GestionnaireTaches::new();
        let id1 = gestionnaire.ajouter("Première", 1).unwrap();
        let id2 = gestionnaire.ajouter("Seconde", 1).unwrap();
        assert_eq!((id1, id2), (1, 2));
    }
}
