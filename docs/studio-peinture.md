# Studio d’unités et peinture

Dans le Studio intégré ou dans `EscarmoucheUnitEditor.exe`, cherchez une unité dans **Modèles du jeu**. Un clic prépare une variante indépendante avec les armes, la classe, le bâtiment de production et les caractéristiques du modèle. Choisissez son identifiant et son camp avant de peindre. Les originaux restent intacts. Le camion et l’automitrailleuse utilisent chacun une texture commune aux deux camps.

## Peindre

Ouvrez **Textures**. La vue 3D montre le modèle en pose de repos, avec les pièces mobiles séparées pour certains modèles. La texture à droite et le modèle partagent le même document. **Agrandir la texture** masque la bibliothèque et élargit la vue à plat. **UV** superpose les triangles à l’image.

| Geste | À plat | Sur le modèle |
|---|---|---|
| Clic gauche ou glisser | Appliquer l’outil | Appliquer sur la surface visée |
| Alt + clic gauche | Prélever | Prélever |
| Molette | Zoom au pointeur | Zoom caméra |
| Glisser avec le bouton central | Déplacer l’image | Tourner le modèle |
| Glisser avec le bouton droit | — | Régler la hauteur |
| Ctrl + Z / Ctrl + Y | Annuler / rétablir | Même historique |

Le rayon du pinceau est en pixels de texture. La dureté adoucit le bord. La gomme retrouve la matière du modèle de base. Le pot suit les pixels voisins sur la texture selon sa tolérance. Les parties qui partagent les mêmes UV reçoivent la même peinture. Près d’une couture, réduisez le rayon ou utilisez la vue à plat.

- **Couleur** modifie le RVB de l’albédo. Les corrections de teinte, saturation et luminosité portent sur toute l’image.
- **Masque équipe** règle la part de couleur d’équipe dans l’alpha de l’albédo.
- **Rugosité** agit dans l’alpha de la texture de surface, du lisse au mat. Le RVB contient les normales du moteur.

**Exporter PNG** écrit l’image complète correspondant au canal. Une visionneuse peut afficher le masque comme de la transparence. **Enregistrer dans units/** écrit la fiche et les textures de la variante. L’historique reste en mémoire pendant la session, dans la limite de 32 étapes et 96 Mio.

## Automatiser via MCP

Lancez [le serveur du Studio](UNIT_FORMAT.md#configuration-du-serveur-mcp-json-rpc-20-sur-stdio) à côté du jeu de même version. En développement, définissez `GODOT` et compilez le pont du jeu. Les outils de peinture lancent le moteur sans fenêtre. Fermez ou rechargez une fiche modifiée ailleurs avant de l’enregistrer à nouveau.

1. Consultez `list_unit_templates`, puis `get_unit_template` avec `{"model":"tank"}`.
2. Appelez `create_from_template` avec `{"model":"tank","id":"char_olive","camp":"b"}`. Un identifiant déjà utilisé est refusé.
3. Utilisez `inspect_texture` avec `{"id":"char_olive","points":[[0.5,0.5],{"origin":[0,20,0],"direction":[0,-1,0]}]}`. La réponse contient les dimensions, les limites du modèle, les UV et les prélèvements. Un rayon manqué renvoie `null`.
4. Envoyez les arguments ci-dessous à `paint_texture`. Retirez `dry_run` pour enregistrer. Un rayon manqué annule le lot avant écriture.
5. Contrôlez avec `preview_texture` et `{"id":"char_olive","channel":"color"}` pour obtenir un PNG de 512 pixels maximum.

```json
{
  "id": "char_olive",
  "channel": "color",
  "dry_run": true,
  "operations": [
    {"tool":"brush","color":"#657047","radius":10,"hardness":0.65,"opacity":0.85,
     "points":[[0.50,0.50],[0.52,0.51]]},
    {"tool":"brush","color":"#657047","radius":6,
     "points":[{"origin":[0,20,0],"direction":[0,-1,0]}]}
  ]
}
```

Les coordonnées UV vont de 0 à 1 depuis le coin supérieur gauche. Les rayons sont locaux au modèle de repos, en mètres, avec Y vers le haut. Un lot contient 1 à 64 opérations sur un même canal. Pour `team` et `roughness`, utilisez `value` de 0 à 1. Les autres outils sont `erase`, `fill` (un point, `tolerance`) et `adjust` (couleur uniquement, `hue`, `saturation`, `brightness`). Le serveur crée une nouvelle image par lot enregistré et conserve les fichiers précédents. Il accepte les textures jusqu’à 4096 pixels par côté et les maillages personnalisés GLB compatibles.
