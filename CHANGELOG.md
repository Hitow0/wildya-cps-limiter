# Changelog

Toutes les évolutions notables sont consignées ici. Format : [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/). Versions : [Semantic Versioning](https://semver.org/lang/fr/).

## [Non publié]

### Ajouté

- Dépôt initial : README, documentation produit, design et architecture, ADR-001 acceptée.
- Règles Git, modèles d'issues et de pull request, CODEOWNERS.
- CI initiale : vérification de la documentation (Markdown, liens) et recherche de secrets.
- Tickets WCL-001 à WCL-044 et feuille de route.
- Prototype du moteur d'entrée (WCL-021) : sonde `wcl-probe`, banc `wcl-bench`, CI du prototype, premiers résultats mesurés.

### Modifié

- Lissage : n'agit plus qu'à partir de N − 3 appuis transmis dans la seconde. Mesuré en jeu, il retirait 10 % des clics d'un butterfly sous la limite (ADR-001, D3).
