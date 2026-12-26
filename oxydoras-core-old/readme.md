Application
StateManager
GameState
Scene
SceneView
SceneHooks
Input
Assets

Apres incubation dans alpha :
RenderGraph
FrameGraph
ResourceHandle
AssetManager
Scene
SceneView
RenderPass Trait
Input
GameState

+------------------------------------------------------+
|                  PersistentContext                   |
+------------------------------------------------------+
| Renderer                                              |
| InputManager                                          |
| AssetManager                                          |
| JobSystem                                             |
| ...                                                   |
+------------------------------------------------------+

                |
                v

+------------------------------------------------------+
|                GameStateManager                      |
+------------------------------------------------------+
| GameplayState                                         |
| PauseState                                            |
| LoadingState                                          |
+------------------------------------------------------+

                |
                v

+------------------------------------------------------+
|                 GameStateContext                     |
+------------------------------------------------------+
| Scene                                                 |
| ECS World                                             |
| Camera                                                |
| Runtime Resources                                     |
+------------------------------------------------------+

                |
                v

+------------------------------------------------------+
|                  FrameContext                        |
+------------------------------------------------------+
| InputState                                            |
| CommandQueues                                         |
| DeltaTime                                             |
| SceneViews                                            |
| FrameIndex                                            |
+------------------------------------------------------+

Bootstrap
quelques secondes

Persistent
durée application

GameState
durée état

Frame
durée frame