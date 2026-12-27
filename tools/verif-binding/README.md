# verif-binding

Compare le binding écrit à la main (`oxydoras-ext-vulkan/src/binding`) au registre officiel de Khronos et signale chaque écart.

## Pourquoi

Rust ne peut pas vérifier un binding. Quand tu écris `unsafe extern "system" fn(...) -> VkResult`, le compilateur te croit sur parole. Si la fonction C ne retourne rien, tout compile, et le programme lit une valeur qui traînait dans un registre du processeur. Seule une comparaison avec la définition d'origine révèle ce genre d'erreur.

## Comment ça marche

1. **La référence** est `vk.xml`, dans le dépôt [Vulkan-Headers](https://github.com/KhronosGroup/Vulkan-Headers). Khronos génère `vulkan_core.h` à partir de ce fichier : il contient les mêmes informations, plus faciles à lire pour un programme (`src/registry.rs`).
2. **Le binding** est lu avec `syn`, la bibliothèque qui analyse la syntaxe Rust, sans le compiler. Il peut donc être incomplet (`src/binding.rs`).
3. **La comparaison** associe chaque élément à son équivalent C (`src/check.rs`).

| Élément | Ce qui est comparé |
| --- | --- |
| Structures et unions | `#[repr(C)]`, nombre et ordre des champs, type de chaque champ, tailles des tableaux |
| `s_type` | la valeur écrite dans les constructeurs correspond bien à la structure |
| Énumérations et drapeaux | largeur de l'entier, valeur de chaque constante, appartenance au bon type |
| Extensions | le nom existe |
| Fonctions | convention d'appel, retour, nombre, ordre et type des paramètres |
| Chargement | le nom chargé (`b"vkCmdDraw\0"`) correspond à la signature du champ qui le reçoit |

Si tous les champs ont le bon type dans le bon ordre, `#[repr(C)]` garantit la même disposition en mémoire qu'en C : il n'y a pas besoin de mesurer les tailles.

Ce qui manque dans le binding n'est jamais signalé, puisque tu ajoutes les fonctions au besoin.

## Erreurs et avertissements

- **Erreur** : le binding contredit Vulkan. La vérification échoue.
- **Avertissement** : nom différent, `*const` au lieu de `*mut`, élément impossible à vérifier. La vérification réussit quand même.

Un écart volontaire se déclare dans `verif-binding.toml`, avec sa raison.

## Lancer la vérification chez toi

Depuis la racine du dépôt :

```sh
git clone --depth 1 --branch v1.4.372 https://github.com/KhronosGroup/Vulkan-Headers target/vulkan-headers
cargo run --manifest-path tools/verif-binding/Cargo.toml -- --registre target/vulkan-headers/registry/vk.xml --binding oxydoras-ext-vulkan/src/binding
```

## Limites

- Les wrappers (durées de vie, tailles de slices, erreurs ignorées) ne sont pas vérifiés : le registre ne dit rien de l'API Rust.
- Les handles sont vérifiés pour une cible 64 bits. En 32 bits, `VkNonDispatchableHandle` devrait être un `u64`.
- Les types du système (`HWND`, `HINSTANCE`, etc.) et les champs de bits C sont à vérifier à la main.
