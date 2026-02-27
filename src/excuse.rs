use colored::Colorize;
use rand::prelude::IndexedRandom;

const INTROS: &[&str] = &[
    "J'ai passé",
    "J'ai perdu",
    "J'ai investi",
    "J'ai consacré",
    "J'ai cramé",
    "J'ai sacrifié",
];

const DURATIONS: &[&str] = &[
    "toute la matinée",
    "3h",
    "la journée d'hier",
    "tout l'aprem",
    "ma soirée",
    "6h",
    "deux jours",
    "48h non-stop",
];

const PROBLEMS: &[&str] = &[
    "à debug un segfault",
    "à me battre avec Docker",
    "à comprendre pourquoi le CI passe pas",
    "sur un race condition",
    "à chercher un bug qui était en fait une feature",
    "à fix un test flaky",
    "à résoudre un conflit de merge",
    "sur un memory leak",
    "à comprendre la doc de Kubernetes",
    "à rollback un déploiement foireux",
    "à debug un problème de CORS",
    "sur un deadlock en prod",
    "à migrer une dépendance deprecated",
    "à comprendre un regex de 200 caractères",
    "à fix un bug qui apparaît qu'en prod",
    "sur un problème de timezone",
    "à debug un websocket qui drop random",
    "à comprendre pourquoi ça marche en local mais pas en staging",
    "à résoudre un OOM kill sur le pod",
    "sur un problème de certificat SSL expiré",
];

const CAUSES: &[&str] = &[
    "qui venait d'un espace en trop",
    "à cause d'un cache qui se vidait pas",
    "parce que quelqu'un a push sur main sans review",
    "à cause d'une variable d'env manquante",
    "qui était lié à un off-by-one",
    "parce que la version de Node était pas la bonne",
    "à cause d'un import circulaire",
    "qui existait depuis 3 ans sans que personne le remarque",
    "parce que le .env était pas dans le .gitignore",
    "à cause d'un null pointer déguisé en optional",
    "qui venait en fait du code d'un stagiaire de 2019",
    "parce que quelqu'un avait hardcodé un token en dur",
    "à cause d'une migration de base pas jouée",
    "qui marchait sur la machine de personne sauf la mienne",
    "parce que le Dockerfile utilisait latest",
    "à cause d'un JSON mal formaté",
    "qui venait d'un copier-coller de Stack Overflow",
    "parce que quelqu'un a désactivé les logs en prod",
];

const CONCLUSIONS: &[&str] = &[
    "Du coup j'ai pas avancé sur mon ticket.",
    "Bref, je reprends le sprint demain.",
    "J'ai mis un TODO pour plus tard.",
    "J'ai ouvert un ticket pour tracker ça.",
    "C'est mergé mais faut surveiller la prod.",
    "J'ai revert en attendant.",
    "Du coup le ticket est blocked.",
    "J'ai ping l'équipe infra, on attend leur retour.",
    "Je pense qu'on devrait refacto tout le module.",
    "Bref, c'est la vie de dev.",
    "J'ai laissé un commentaire dans le code pour le prochain.",
    "Faudrait qu'on en parle en rétro.",
];

pub fn generate() {
    let mut rng = rand::rng();

    let intro = INTROS.choose(&mut rng).unwrap();
    let duration = DURATIONS.choose(&mut rng).unwrap();
    let problem = PROBLEMS.choose(&mut rng).unwrap();
    let cause = CAUSES.choose(&mut rng).unwrap();
    let conclusion = CONCLUSIONS.choose(&mut rng).unwrap();

    println!();
    println!(
        "  {} {} {} {}",
        intro.yellow().bold(),
        duration.white(),
        problem.red(),
        cause.dimmed()
    );
    println!("  {}", conclusion.cyan().italic());
    println!();
}
