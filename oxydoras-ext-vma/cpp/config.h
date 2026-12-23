// Les réglages de VMA. Ils changent la forme de `VmaVulkanFunctions` : tous les fichiers C++ passent par ici.
#pragma once

// VMA demande chaque fonction Vulkan à `vkGetInstanceProcAddr` et `vkGetDeviceProcAddr`, donnés à la création. Il n'est
// donc lié à aucune bibliothèque Vulkan.
#define VK_NO_PROTOTYPES
#define VMA_STATIC_VULKAN_FUNCTIONS 0
#define VMA_DYNAMIC_VULKAN_FUNCTIONS 1

// Oxydoras demande Vulkan 1.3.
#define VMA_VULKAN_VERSION 1003000

// `vmaBuildStatsString` n'est pas dans le binding.
#define VMA_STATS_STRING_ENABLED 0

#include "vk_mem_alloc.h"
