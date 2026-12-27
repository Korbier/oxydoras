# Code tiers

Copies exactes, à ne pas modifier. Les réglages sont dans `../cpp/config.h`.

| Dossier | Origine | Version | Commit | Licence |
| --- | --- | --- | --- | --- |
| `vma` | [VulkanMemoryAllocator](https://github.com/GPUOpen-LibrariesAndSDKs/VulkanMemoryAllocator) | 3.5.0 | `0f1a757da579831283413295cc7f3b47eb521c77` | MIT |
| `vulkan-headers` | [Vulkan-Headers](https://github.com/KhronosGroup/Vulkan-Headers) | 1.4.372 | `b32b336a4e540ca06c830c48deee337b6f5bca20` | Apache-2.0 ou MIT |

Les en-têtes de Vulkan sont là pour que VMA compile sans le SDK Vulkan. Leur version est celle à laquelle `tools/verif-binding` compare le binding. Seuls les fichiers dont VMA a besoin sont copiés.

## Changer de version

1. Remplacer les fichiers, puis les versions et les commits de ce tableau.
2. Lancer `cargo test -p oxydoras-ext-vma` : le test compare chaque structure et chaque constante du binding à celles du C++. Il ne voit pas un champ ou une fonction ajoutés par VMA, ni une signature changée : lire aussi son `CHANGELOG.md`.
3. Lancer `cargo test -p oxydoras-ext-vulkan`.
