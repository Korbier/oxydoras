# 2. Les sons et les effets

[Sommaire](README.md) · Précédent : [Écrire un morceau](01-ecrire-un-morceau.md) · Suivant : [Utiliser le crate](03-utiliser-le-crate.md)

Un son est une suite d'étapes, un peu comme une chaîne de post-process :

```mermaid
flowchart LR
    source["l'instrument<br/>s, note, unison"] --> low["filtre passe-bas<br/>lpf, lpenv"]
    low --> high["filtre passe-haut<br/>hpf"]
    high --> envelope["enveloppe<br/>attack … release"]
    envelope --> distort["saturation<br/>distort"]
    distort --> volume["volume et place<br/>gain, pan"]
    volume --> orbit["orbite<br/>delay, room, duck"]
    orbit --> output["mélange"]
```

Chaque réglage est une fonction à écrire après un point : `.lpf(800)`. Sa valeur peut être un nombre, un motif (`"<400 800>"`), une [courbe](01-ecrire-un-morceau.md#les-courbes) ou un [paramètre](01-ecrire-un-morceau.md#les-paramètres). Un nombre hors des limites est ramené à la limite.

## Les instruments

| `s(…)` | Le son |
| --- | --- |
| `sine` | Une onde pure et douce : un sous-grave, un sifflement |
| `triangle`, ou `tri` | Un peu plus de caractère, encore doux. C'est l'instrument par défaut |
| `square` | Creux, comme une vieille console |
| `sawtooth`, ou `saw` | Riche et brillant : la base de beaucoup de sons électro, une fois filtré |
| `supersaw` | Plusieurs dents de scie : [voir plus bas](#les-ondes-larges) |
| `white` | Du bruit : du vent, un souffle, une montée |
| `bd`, `sd` | La grosse caisse, la caisse claire |
| `hh`, `oh` | Le charleston fermé, puis ouvert : une petite cymbale |
| `cp`, `rim` | Des mains qui claquent, un coup sur le bord du tambour |

Une onde dure autant que sa note. Un coup de batterie a sa propre durée et sa propre hauteur : `note` ne le change pas.

`s("bd:3:0.5")` marche aussi, comme dans Strudel. Le deuxième nombre choisit une variante, et il est ignoré, car chaque son n'en a qu'une. Le troisième est le volume.

## Volume et place

| Réglage | Défaut | Effet |
| --- | --- | --- |
| `gain` | 1 | Le volume, de 0 à 4 |
| `pan` | 0,5 | La place : 0 à gauche, 1 à droite |

## L'enveloppe

Le volume d'une note au fil du temps. Elle monte, redescend un peu, tient, puis s'éteint :

```text
volume
  1 |    /\
    |   /  \
    |  /    \____________  sustain
    | /                  \
  0 |/____________________\____
     attack decay          release
                          ^ la fin de la note
```

| Réglage | Autres noms | Défaut | Effet |
| --- | --- | --- | --- |
| `attack` | `att` | 0,005 s | Le temps de monter |
| `decay` | `dec` | 0,1 s | Le temps de redescendre jusqu'à `sustain` |
| `sustain` | `sus` | 0,7 | Le volume tenu, de 0 à 1 |
| `release` | `rel` | 0,05 s | Le temps de s'éteindre, une fois la note finie |
| `adsr` | | | Les quatre à la fois : `.adsr(".01:.1:.5:.2")` |

- Un son **percussif**, qui s'éteint seul : `.decay(.1).sustain(0)`.
- Une **nappe**, douce et continue : `.attack(.3).release(.8)`.

## Les filtres

Un filtre passe-bas (`lpf`) retire ce qui est au-dessus d'une fréquence, en hertz. Un filtre passe-haut (`hpf`) retire ce qui est au-dessous. L'oreille entend de 20 à 20 000 Hz.

| Réglage | Autres noms | Défaut | Effet |
| --- | --- | --- | --- |
| `lpf` | `cutoff`, `ctf`, `lp` | Aucun filtre | La limite du passe-bas. `.lpf("800:10:2")` règle aussi `lpq` et `lpenv` |
| `lpq` | `resonance` | 0 | Fait ressortir ce qui est autour de la limite, de 0 à 40 dB. C'est le son « acide » de la techno |
| `ftype` | | `12db` | La pente. `24db` est plus raide, donc plus sourd. `ladder` donne `24db` |
| `hpf` | `hp`, `hcutoff` | Aucun filtre | La limite du passe-haut. Utile pour laisser le grave à la basse |

### Le filtre qui bouge

Ouvrir le filtre au départ de chaque note, puis le refermer, donne un son bien plus vivant. Le mouvement a sa propre enveloppe :

| Réglage | Autres noms | Défaut | Effet |
| --- | --- | --- | --- |
| `lpenv` | `lpe` | 0 | La hauteur du mouvement, en octaves, de -10 à 10. Une octave double la fréquence |
| `lpattack` | `lpa` | 0,005 s | Le temps de s'ouvrir |
| `lpdecay` | `lpd` | 0,14 s | Le temps de se refermer jusqu'à `lpsustain` |
| `lpsustain` | `lps` | 0 | Ce qui reste ouvert, de 0 à 1 |
| `lprelease` | `lpr` | 0,1 s | Le temps de revenir, une fois la note finie |

```js
setcpm(130/4)
acide: note("c2 c2 eb2 c3 c2 bb1 c2 eb2").fast(2).s("sawtooth").lpf(300).lpq(12).lpenv(3).lpd(.12).ftype("24db")
```

## Les ondes larges

`supersaw` joue plusieurs dents de scie presque à la même hauteur. Le son devient épais, et occupe tout l'espace entre les deux oreilles.

| Réglage | Autre nom | Défaut | Effet |
| --- | --- | --- | --- |
| `unison` | | 5 | Le nombre d'ondes, de 1 à 9 |
| `detune` | `det` | 0,18 | L'écart entre la plus grave et la plus aiguë, en demi-tons |
| `spread` | | 0,6 | La place entre les oreilles : 0 au centre, 1 des deux côtés |

Chaque onde a un coût : neuf ondes sur un accord de quatre notes en font trente-six à calculer.

## La saturation

`distort` (ou `dist`) écrase les pics de l'onde, ce qui ajoute du grain. 0 ne change rien, et 10 ne laisse presque plus rien de l'onde de départ. Le son devient plus fort : la deuxième valeur le ramène, comme dans `.distort("2:.8")`.

## Écho et réverbération

L'**écho** répète le son, de plus en plus faible. La **réverbération** imite une pièce : des milliers d'échos si serrés qu'on ne les distingue plus.

| Réglage | Autres noms | Défaut | Effet |
| --- | --- | --- | --- |
| `delay` | | 0 | Ce qui part dans l'écho, de 0 à 1. `.delay(".5:.25:.6")` règle les trois |
| `delaytime` | `delayt`, `dt` | 0,25 s | Le temps entre deux échos, jusqu'à 2 s |
| `delayfeedback` | `delayfb`, `dfb` | 0,5 | Ce qui reste d'un écho au suivant, 0,9 au plus |
| `room` | | 0 | Ce qui part dans la réverbération, de 0 à 1. `.room(".5:4")` règle aussi sa durée |
| `roomsize` | `rsize`, `sz`, `size` | 2 s | Le temps de s'éteindre, de 0,1 à 10 s |

Un écho qui tombe sur le rythme sonne mieux. À 120 temps par minute, un temps dure 0,5 s : essaie `.25`, ou `.375`.

### Les orbites

Un écho et une réverbération par note coûteraient trop cher. Les notes d'une même **orbite** sont donc additionnées d'abord, et l'effet est calculé une seule fois, comme un post-process sur une passe entière.

`orbit` (ou `o`) choisit l'orbite, de 1 à 12. Tout est dans la 1 par défaut. Deux pistes qui veulent un écho ou une pièce différents ont besoin de **deux orbites**. Dans la même, le réglage de la dernière note partie vaut pour toutes.

## Le pompage

À chaque coup de grosse caisse, le reste du morceau s'efface, puis revient. C'est la respiration typique de la musique électronique.

| Réglage | Autres noms | Défaut | Effet |
| --- | --- | --- | --- |
| `duck` | `duckorbit` | Aucune | Les orbites qui s'effacent : `.duck("2:3")` |
| `duckdepth` | | 1 | Jusqu'où : 1 les coupe entièrement |
| `duckattack` | `duckatt`, `datt` | 0,1 s | Le temps de revenir |

```js
setcpm(122/4)
kick: s("bd*4").duck("2").duckattack(.28).duckdepth(.85)
pads: note("<[c3,eb4,g4] [ab2,c4,eb4]>").s("supersaw").unison(7).detune(.3).spread(.9).lpf(3000).attack(.15).release(.6).gain(.6).room(".5:4").orbit(2)
```

La grosse caisse reste dans l'orbite 1. Si elle effaçait sa propre orbite, elle s'effacerait elle-même.

## Écrire un bruitage

Un bruitage est un morceau d'un seul cycle, que le jeu charge avec `load_sound`. `setcpm(60)` donne un cycle d'une seconde, et `.sustain(0)` éteint le son tout seul :

```js
setcpm(60)
choc: note("c5").s("triangle").decay(.09).sustain(0).release(.03).gain(2).room(".15:.6")
souffle: s("hh").gain(.8)
```

Quelques pistes pour commencer :

| Le son | Une recette |
| --- | --- |
| Un choc léger | `triangle`, `decay` court |
| Un choc lourd | `s("bd")`, avec un peu de `distort` |
| Une réussite | Des notes qui montent : `note("[c5 eb5 g5 c6]")` |
| Un échec | Des notes qui descendent, avec un `lpf` bas |
| Un souffle, une explosion | `white`, `lpf`, et `decay` plus long |

La page [Audio](../oxydoras-core/12-audio.md#jouer-un-bruitage) montre comment le jouer. L'exemple `1018_sounds` contient cinq bruitages à copier.

## Équilibrer un morceau

- **Les pistes s'additionnent.** À la sortie, le mélange est retenu en douceur près de la limite, à partir de 0,7. Au-delà, tout s'écrase et perd son relief : baisse des `gain` plutôt que d'en monter un.
- **Une seule piste dans le grave.** Une basse et une nappe graves se brouillent. Un `.hpf(180)` sur la nappe laisse la place à la basse.
- **De la place pour les bruitages.** Une musique à plein volume les couvre. `music.set_volume(0.5)`, côté jeu, règle cela sans toucher au morceau.

## Voir aussi

- Tests : `004_notes.rs`, `005_synth.rs`, `010_effects.rs`.
- Exemples : `3001_first_song`, sans écho ni saturation, puis `3003_modern_song`, qui les utilise tous.
