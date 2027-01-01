# Anglais

Application Rust en terminal pour réviser les verbes irréguliers anglais : affiche une traduction française, fait saisir le prétérit et le participe passé, puis corrige la réponse. Les formes peuvent aussi être lues à voix haute.

## Lancer l'application

```bash
cargo run --release
```

La lecture à voix haute nécessite `spd-say` (Linux) ou `say` (macOS). En leur absence, l'application signale le problème et reste utilisable sans diction.

La progression est enregistrée dans `anglais/progress.tsv`, sous `XDG_STATE_HOME` si défini, sinon sous `APPDATA` ou `~/.local/state`. Une bonne réponse espace les révisions (1, 3, 7 jours, puis jusqu'à 30 jours) ; une erreur programme une nouvelle révision après 10 minutes.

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
