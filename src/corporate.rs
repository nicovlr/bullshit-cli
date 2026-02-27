use colored::Colorize;
use rand::prelude::IndexedRandom;

const INTROS: &[&str] = &[
    "Il faut qu'on",
    "On doit absolument",
    "L'objectif du Q3 c'est de",
    "Pour le prochain sprint il faudra",
    "Le board attend qu'on",
    "Dans une optique de croissance, on va",
    "Pour rester compétitifs il faut",
    "Suite au feedback des stakeholders, on doit",
    "Dans le cadre de la transformation digitale, on va",
    "Pour maximiser la valeur ajoutée, il faut",
    "Le C-level a décidé qu'on devait",
    "D'un point de vue stratégique, on doit",
];

const VERBS: &[&str] = &[
    "synergiser",
    "leverager",
    "disrupter",
    "pivoter sur",
    "scaler",
    "itérer sur",
    "benchmarker",
    "onboarder",
    "uberiser",
    "gamifier",
    "cloudifier",
    "agiliser",
    "deep-diver dans",
    "brainstormer sur",
    "streamliner",
    "optimiser le ROI de",
    "co-construire",
    "évangéliser",
];

const OBJECTS: &[&str] = &[
    "nos pipelines",
    "le framework agile",
    "la roadmap produit",
    "l'écosystème digital",
    "le backlog",
    "nos OKRs",
    "la stack technique",
    "le funnel de conversion",
    "notre proposition de valeur",
    "les KPIs cross-fonctionnels",
    "la data platform",
    "le delivery",
    "notre go-to-market",
    "les user stories",
    "le MVP",
    "notre culture DevOps",
    "le workflow end-to-end",
    "la customer journey",
];

const CONCLUSIONS: &[&str] = &[
    "pour maximiser l'impact business.",
    "dans une approche data-driven.",
    "avec une vision customer-centric.",
    "pour rester best-in-class.",
    "en mode lean et agile.",
    "pour créer de la valeur ajoutée.",
    "avec un mindset growth-hacking.",
    "tout en restant aligned avec la vision.",
    "pour atteindre l'excellence opérationnelle.",
    "dans un esprit de continuous improvement.",
    "avec un focus sur le time-to-market.",
    "pour booster notre vélocité.",
    "en capitalisant sur nos learnings.",
    "avec une approche test-and-learn.",
    "pour driver l'innovation.",
    "dans une logique de scalabilité.",
    "en gardant le ownership end-to-end.",
    "pour délivrer de la valeur incrémentale.",
];

pub fn generate() {
    let mut rng = rand::rng();

    let intro = INTROS.choose(&mut rng).unwrap();
    let verb = VERBS.choose(&mut rng).unwrap();
    let object = OBJECTS.choose(&mut rng).unwrap();
    let conclusion = CONCLUSIONS.choose(&mut rng).unwrap();

    println!();
    println!(
        "  {} {} {} {}",
        intro.blue().bold(),
        verb.magenta().bold(),
        object.white(),
        conclusion.cyan().italic()
    );
    println!();
}
