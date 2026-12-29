# Tests de oxydoras-ext-vulkan

Chaque test est aussi un exemple : il montre comment se servir du binding, puis vérifie le résultat. Ils tournent sans fenêtre et sans GPU, grâce à **lavapipe**, le pilote Vulkan de Mesa qui calcule tout sur le CPU. Pour apprendre à se servir du crate, commence plutôt par sa [documentation](../../doc/oxydoras-ext-vulkan/README.md).

| Fichier | Ce qu'il montre |
| --- | --- |
| `000_instance.rs` | Charger Vulkan, créer une instance, lister les GPU |
| `001_chaining.rs` | Étendre une structure avec `push_next` (sans pilote) |
| `002_device.rs` | Choisir une queue, activer dynamic rendering, créer un device, utiliser `for_device` |
| `003_buffer.rs` | Copier un buffer avec le GPU et relire le résultat |
| `004_validation.rs` | Des fautes commises exprès, que les validation layers doivent signaler |
| `005_errors.rs` | Recevoir les erreurs de Vulkan, et lire une liste de taille inconnue |
| `006_triangle.rs` | Dessiner un triangle indexé et vérifier ses pixels (le dessin est dans `common/triangle.rs`) |
| `007_swapchain.rs` | Utiliser les extensions : messages de debug, surface, swapchain, présentation |
| `008_timestamp.rs` | Mesurer la durée d'une copie sur le GPU avec des timestamps |
| `009_sizes.rs` | Allouer plusieurs objets d'un coup, et ce qui arrive quand une slice n'a pas la bonne taille |
| `010_messages.rs` | Afficher les messages de Vulkan avec `tracing`, et choisir lesquels |
| `011_descriptors.rs` | Décrire les ressources d'un shader et remplir un descriptor set |
| `012_formats.rs` | Changer la disposition d'une image selon son format (sans pilote) |
| `013_wrappers.rs` | Créer les objets avec les wrappers, de l'instance au pipeline |
| `014_toolkit_device.rs` | Créer un device, ses queues, un buffer, une image, un shader et un layout de descriptors avec toolkit, avec une extension, le bindless ou le dynamic rendering |
| `015_wrappers_swapchain.rs` | Créer un swapchain avec les wrappers, puis le recréer pour changer de taille ; il garde en vie le device, la surface et l'instance |
| `016_toolkit_swapchain.rs` | Créer et recréer un swapchain avec toolkit, qui choisit le format, le mode de présentation et la taille |
| `017_wrappers_triangle.rs` | Dessiner le triangle de `006` avec les wrappers et toolkit, puis vérifier ses pixels |
| `018_memory.rs` | Partager la mémoire du GPU entre plusieurs buffers et images de toolkit |
| `019_gpu_selection.rs` | Choisir le GPU et ses queues avec toolkit, comprendre un refus, et mesurer le temps du GPU avec `synchronization2` |
| `020_debugger.rs` | Choisir les messages de Vulkan à recevoir avec les wrappers, y compris pendant la création et la destruction de l'instance |
| `021_vma.rs` | Confier la mémoire à VMA avec les wrappers, et savoir combien il en reste |
| `022_toolkit_commands.rs` | Dessiner le triangle de `017` avec le `CommandPool` et le `CommandBuffer` de toolkit, qui suit la disposition de l'image |
| `023_layouts.rs` | Changer la disposition des images avec toolkit : profondeur, couleur relue, et images du swapchain sur plusieurs frames |
| `024_copies.rs` | Remplir un buffer et une image en plusieurs morceaux, et ce qui arrive quand une copie déborde |
| `025_queue.rs` | Envoyer des command buffers avec la `Queue` de toolkit : plusieurs à la fois, ou l'un après l'autre avec un sémaphore |
| `026_indirect_draw.rs` | Dessiner plusieurs objets en une commande, avec des paramètres que le GPU lit dans un buffer, et une couleur donnée par push constant |
| `027_pipeline.rs` | Créer des pipelines avec toolkit : ce que font la profondeur et l'ordre des sommets, choisir les faces à dessiner, partager un layout, et comprendre un refus |
| `028_descriptor_sets.rs` | Donner des buffers et des textures aux shaders : `link` avec ses propres types, tableaux, décalages dynamiques, bindless, et réutiliser un pool |
| `029_frames.rs` | Tout créer avec le `Context` de toolkit, puis enchaîner les frames : deux en vol, `acquire`, `submit`, `present`, changement de taille et fenêtre réduite |
| `030_buffer_rewrite.rs` | Changer un vertex buffer déjà utilisé par la frame précédente, sans attendre le GPU : où mettre les barrières |
| `031_toolkit_only.rs` | Se servir du moteur sans fenêtre avec toolkit seulement, comme un autre crate : `Instance`, `Semaphore`, `Fence`, limites du GPU et mémoire disponible |
| `032_timestamps.rs` | Mesurer le temps du GPU avec un `TimestampPool`, et le réutiliser à chaque frame |

Les numéros vont du plus simple au plus évolué : pour découvrir le binding, lis-les dans l'ordre.

Les fonctions du binding sont `unsafe` : Vulkan ne vérifie pas ce qu'on lui donne. Écrire `unsafe { ... }` autour d'un appel, c'est garantir que ses handles sont valides et que l'ordre des appels est bon. Le contrat complet est en tête de `src/binding/mod.rs`. Dans les tests, les validation layers le contrôlent. Les wrappers s'en chargent à ta place.

Hors de ce crate, les wrappers sont privés. Les tests y ont accès grâce à la feature `low-level`, que `Cargo.toml` active pour eux.

## Lancer les tests

Sous Ubuntu ou Debian :

```sh
sudo apt install libvulkan1 mesa-vulkan-drivers vulkan-validationlayers
export VK_DRIVER_FILES=/usr/share/vulkan/icd.d/lvp_icd.json
cargo test -p oxydoras-ext-vulkan
```

- Le nom du fichier varie selon la version de Mesa (`lvp_icd.x86_64.json` par exemple).
- Sans `VK_DRIVER_FILES`, les tests utilisent le premier GPU de la machine. C'est utile aussi : lavapipe tolère des erreurs qu'un vrai pilote ne pardonne pas.
- Sous Windows, le [SDK Vulkan](https://vulkan.lunarg.com/) fournit les validation layers, et les tests utilisent alors ton GPU. Le test de présentation de `007_swapchain.rs` et ceux de `015_wrappers_swapchain.rs`, `016_toolkit_swapchain.rs` et `029_frames.rs` sont ignorés, avec un message, si le pilote ne propose pas `VK_EXT_headless_surface`.
- cargo s'arrête au premier fichier en échec. Pour tous les lancer quand même : `cargo test -p oxydoras-ext-vulkan --no-fail-fast`
- Pour un seul fichier, avec ses messages : `cargo test -p oxydoras-ext-vulkan --test 000_instance -- --nocapture`

L'action GitHub « CI » lance la même commande à chaque push sur `main` et sur chaque pull request qui touche au code.

Pour obtenir l'exemple `2000_triangle_binding` en exécutable Windows, debug et release, lance l'action « Exécutables Windows » à la main : onglet Actions, bouton « Run workflow ». Elle part toujours de `main`, et les fichiers se téléchargent en bas de la page de l'exécution, section « Artifacts ». Il leur faut les validation layers, donc le SDK Vulkan.

## Essayer une autre version de Vulkan

Par défaut, les tests chargent le Vulkan du système. `OXYDORAS_VULKAN` donne le chemin d'une autre bibliothèque, pour les tests comme pour l'exemple `2000_triangle_binding`. Sous PowerShell :

```powershell
$env:OXYDORAS_VULKAN = "C:\chemin\vers\vulkan-1.dll"
cargo test -p oxydoras-ext-vulkan
Remove-Item Env:OXYDORAS_VULKAN   # pour revenir au Vulkan du système
```

- Cette bibliothèque est le loader : il apporte les fonctions, donc il doit être en version 1.3 au moins. La version du GPU vient de son pilote, que `VK_DRIVER_FILES` permet de choisir.
- Dans une application, `VkLibrary::system()` charge le Vulkan installé, et `unsafe { VkLibrary::new(path) }` une autre bibliothèque.

## Voir le triangle à l'écran

Les tests dessinent hors écran, donc rien ne s'affiche. Sous Windows, cet exemple d'`oxydoras-example` ouvre une fenêtre avec le même triangle :

```sh
cargo run -p oxydoras-example --example 2000_triangle_binding
```

Son code est dans `oxydoras-example/examples/2000_triangle_binding/window.rs` : surface Windows, swapchain, boucle de rendu, changement de taille. À la fermeture, il signale lui aussi ce que les validation layers ont trouvé. Il a sa propre copie des outils de `common/`.

Pour apprendre à se servir du moteur, voir plutôt les [autres exemples](../../oxydoras-example/README.md).

## Ajouter un test

Règle du projet : un nouveau développement, un nouveau test. Le code est en anglais, noms de fichiers et de tests compris. Les commentaires, la documentation et les messages sont en français.

1. Ajoute une fonction `#[test]` dans le fichier du sujet, ou crée un fichier avec le numéro suivant, comme `tests/033_my_topic.rs` : cargo le trouve tout seul. Les fichiers existants gardent leur numéro.
2. Pars d'un `TestContext`, qui fournit l'instance, le device et la queue :

   ```rust
   mod common;

   use common::TestContext;

   #[test]
   fn does_something() {
       let context = TestContext::new();
       context.execute(|commands| {
           // enregistrer les commandes ici
       });
       // vérifier le résultat avec assert_eq!
   }
   ```
3. Détruis ce que tu as créé. À la fin du test, `TestContext` échoue si les validation layers ont signalé quelque chose, objets oubliés compris.
4. Ajoute une ligne au tableau ci-dessus pour un nouveau fichier.

`common/` contient les outils partagés : le contexte, un buffer accessible au CPU, une image de rendu, une surface sans fenêtre, un triangle et la réception des messages de validation.

## Modifier un shader

Les fichiers `.spv` sont dans le dépôt, pour que les tests ne demandent pas de compilateur. Après une modification, régénère-les (paquet `glslang-tools`, ou SDK Vulkan) :

```sh
cd oxydoras-ext-vulkan/tests/shaders
glslangValidator -V triangle.vert -o triangle.vert.spv
glslangValidator -V triangle.frag -o triangle.frag.spv
glslangValidator -V indirect.vert -o indirect.vert.spv
glslangValidator -V depth.vert -o depth.vert.spv
glslangValidator -V texture.frag -o texture.frag.spv
```

## Ce que ces tests ne disent pas

Ils ne mesurent pas les performances d'un GPU, et ne remplacent pas un essai sur une vraie carte.
