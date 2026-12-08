# Anglais

Petite application en terminal pour réviser les verbes irréguliers anglais : affiche une traduction française, révèle les trois formes et peut les lire à voix haute.

## Lancer l'application

Installez [uv](https://docs.astral.sh/uv/), puis depuis le dossier du projet :

```bash
uv sync
uv run anglais
```

La lecture à voix haute nécessite `spd-say` (Linux) ou `say` (macOS). Sans moteur vocal, l'application reste utilisable en mode silencieux.

## Raccourcis

| Touche | Action |
| --- | --- |
| `Espace` | Révéler les formes et les lire si la diction est activée |
| `L` | Lire les formes en anglais |
| `M` | Activer ou couper la diction |
| `O` ou `Y` | Verbe connu : le retirer de la révision |
| `N` | À revoir : le conserver dans la liste |
| `R` | Recommencer la session |
| `Q` | Quitter |
