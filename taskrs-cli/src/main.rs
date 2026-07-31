//! CLI de `taskrs`, construite avec `clap`, au-dessus de `taskrs-core`.
//!
//! Limite volontaire (voir le livre, chapitre « Créer un CLI avec clap ») :
//! ce CLI garde ses tâches en mémoire, pour la durée d'une seule exécution.
//! Combinez-le avec le chapitre « Persistance des données avec sqlx » pour
//! le faire pointer vers le même fichier `taskrs.db` que `taskrs-api`, et
//! ainsi partager réellement les mêmes tâches entre les deux interfaces.

use clap::{Parser, Subcommand};
use taskrs_core::GestionnaireTaches;

#[derive(Parser)]
#[command(name = "taskrs", version, about = "Gestionnaire de tâches en ligne de commande")]
struct Cli {
    #[command(subcommand)]
    commande: Commande,
}

#[derive(Subcommand)]
enum Commande {
    /// Ajoute une nouvelle tâche
    Ajouter {
        /// Le titre de la tâche
        titre: String,

        /// La priorité, de 1 (basse) à 5 (urgente)
        #[arg(short, long, default_value_t = 3)]
        priorite: u8,
    },
    /// Liste toutes les tâches
    Lister {
        /// N'affiche que les tâches non terminées
        #[arg(long)]
        en_cours: bool,
    },
    /// Marque une tâche comme terminée
    Terminer {
        /// L'identifiant de la tâche
        id: u32,
    },
}

fn main() {
    let cli = Cli::parse();
    let mut gestionnaire = GestionnaireTaches::new();

    match cli.commande {
        Commande::Ajouter { titre, priorite } => match gestionnaire.ajouter(&titre, priorite) {
            Ok(id) => println!(
                "Tâche #{} ajoutée : {} (priorité {})",
                id, titre, priorite
            ),
            Err(e) => {
                eprintln!("Erreur : {}", e);
                std::process::exit(1);
            }
        },
        Commande::Lister { en_cours } => {
            let taches: Vec<_> = if en_cours {
                gestionnaire.en_cours()
            } else {
                gestionnaire.toutes().iter().collect()
            };
            for tache in taches {
                let etat = if tache.terminee { "[fait]" } else { "[ ]" };
                println!(
                    "{} #{} {} (priorité {})",
                    etat, tache.id, tache.titre, tache.priorite
                );
            }
        }
        Commande::Terminer { id } => match gestionnaire.terminer(id) {
            Ok(()) => println!("Tâche #{} marquée comme terminée", id),
            Err(e) => {
                eprintln!("Erreur : {}", e);
                std::process::exit(1);
            }
        },
    }
}
