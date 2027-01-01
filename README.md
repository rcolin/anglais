# Anglais

Application Rust en terminal pour réviser les verbes irréguliers anglais : affiche une traduction française, fait saisir le prétérit et le participe passé, puis corrige la réponse. Les formes peuvent aussi être lues à voix haute.

## Lancer l'application

```bash
cargo run --release
```

La lecture à voix haute nécessite `spd-say` (Linux) ou `say` (macOS). Sans moteur vocal, l'application reste utilisable en mode silencieux.

## Raccourcis

| Touche | Action |
| --- | --- |
| Saisie | Entrer la réponse dans le champ actif |
| `Tab` | Passer du prétérit au participe passé |
| `Entrée` | Vérifier la réponse, puis passer au verbe suivant |
| `Espace` | Révéler la solution sans répondre |
| `L` | Lire les formes en anglais après révélation |
| `M` | Activer ou couper la diction après révélation |
| `F5` | Recommencer la session |
| `Q`, `Échap` ou `Ctrl+C` | Quitter |
