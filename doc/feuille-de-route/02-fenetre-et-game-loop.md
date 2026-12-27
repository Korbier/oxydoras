# 02. Fenêtre et game loop

[Sommaire](README.md) · Précédent : [Architecture](01-architecture.md) · Suivant : [Entrées](03-entrees.md)

## But

Ouvrir une fenêtre, et faire avancer le jeu à la même vitesse sur toutes les machines, quel que soit le nombre d'images par seconde.

## Ce qu'on a déjà

- [`window.rs`](../../oxydoras-example/examples/2001_triangle_toolkit/window.rs) de l'exemple `2001` : winit 0.30, création dans `resumed`, `Resized`, fenêtre réduite, erreurs gardées pour `main`. À reprendre presque tel quel.
- Depuis le 26 décembre 2026, [`FrameClock`](../../oxydoras-core/src/application/frame_clock.rs) et la pile d'états [`GameStateManager`](../../oxydoras-core/src/application/game_state/mod.rs), reprise de l'ancien moteur. Les états remplacent les étapes `FixedUpdate` et `Update` proposées plus bas. La fenêtre et la boucle sont dans [`application`](../../oxydoras-core/src/application/mod.rs), et les frames dans [`Presenter`](../../oxydoras-core/src/rendering/frame/presenter.rs).
- `SwapChain::recreate` et `VkError::SwapChainZeroExtent`, qui gèrent les changements de taille.

## Rester sur winit 0.30

La 0.31 est encore en bêta (`0.31.0-beta.5`, décembre 2026) et change `ApplicationHandler`. L'exemple `2001` et le support winit d'imgui sont en 0.30. Garder winit dans `app/` et `input/` rendra le passage à la 0.31 limité à ces deux modules.

## Le pas de temps fixe

Deux horloges cohabitent :

- **La simulation** avance par pas de durée constante, par exemple 60 par seconde. Mêmes entrées, même résultat : la physique et les tests en dépendent.
- **L'affichage** va aussi vite que l'écran. Selon la frame, il y a donc 0, 1 ou plusieurs pas à simuler.

C'est la méthode de [Fix Your Timestep](https://gafferongames.com/post/fix_your_timestep/) : un accumulateur reçoit le temps réel, et chaque pas en retire sa part.

```rust
/// Transforme un temps réel irrégulier en pas fixes de simulation.
pub struct FrameClock {
    step: Duration,
    accumulator: Duration,
}

impl FrameClock {
    /// Au-delà, le jeu ralentit au lieu de courir après son retard (point d'arrêt du débogueur, fenêtre déplacée, disque lent).
    const MAX_FRAME_TIME: Duration = Duration::from_millis(250);

    pub fn new(steps_per_second: u32) -> Self {
        Self { step: Duration::from_secs(1) / steps_per_second, accumulator: Duration::ZERO }
    }

    /// Combien de pas simuler pour cette frame. `elapsed` : le temps écoulé depuis la précédente.
    pub fn advance(&mut self, elapsed: Duration) -> u32 {
        self.accumulator += elapsed.min(Self::MAX_FRAME_TIME);
        let mut steps = 0;
        while self.accumulator >= self.step {
            self.accumulator -= self.step;
            steps += 1;
        }
        steps
    }

    /// Où se trouve la frame entre les deux derniers pas, de 0 à 1 : sert à interpoler les positions à l'affichage.
    pub fn interpolation(&self) -> f32 {
        self.accumulator.as_secs_f32() / self.step.as_secs_f32()
    }
}
```

**L'interpolation.** À 60 pas par seconde sur un écran à 144 Hz, un objet avance par à-coups. Pour lisser, on garde la position du pas précédent et on affiche un mélange des deux avec `interpolation()`. L'image a alors un pas de retard sur la simulation, ce qui ne se voit pas. À ajouter après coup, seulement sur les objets simulés : la caméra du joueur, elle, suit la souris à chaque frame.

## Trois étapes par frame

| Étape | Fréquence | Ce qu'on y met |
| --- | --- | --- |
| `FixedUpdate` | 0 à N fois par frame | Déplacements, physique, règles du jeu |
| `Update` | 1 fois | Caméra, animations, imgui, calcul des positions dans le monde |
| `Extract` | 1 fois, en dernier | Remplir le snapshot |

```rust
/// Ce qui existe quand la fenêtre est ouverte. Le rendu part avant la fenêtre dont il dépend.
struct Engine {
    renderer: Renderer,
    world: World,
    clock: FrameClock,
    last_frame: Instant,
    /// Le snapshot de la frame précédente, dont on réutilise la mémoire.
    snapshot: RenderSnapshot,
    window: Window,
}

impl Engine {
    fn run_frame(&mut self) -> Result<(), CoreError> {
        // D'abord attendre le GPU : lues après, les entrées sont les plus fraîches possible.
        self.renderer.wait_for_frame()?;

        let elapsed = self.last_frame.elapsed();
        self.last_frame += elapsed;
        for _ in 0..self.clock.advance(elapsed) {
            self.world.run_schedule(FixedUpdate);
            self.world.resource_mut::<Input>().end_step();
        }
        self.world.run_schedule(Update);
        self.world.run_schedule(Extract);

        self.snapshot = take_snapshot(&mut self.world, std::mem::take(&mut self.snapshot));
        let size = self.window.inner_size();
        self.renderer.draw(&self.snapshot, size.width, size.height)
    }
}
```

**Corrigé en l'écrivant.** Avec winit, attendre au début de la frame ne sert à rien : les événements n'arrivent qu'entre deux appels de `window_event`. Dans core, l'attente est donc à la fin de la frame, juste avant de demander la suivante.

**Pourquoi attendre le GPU en premier.** Dans l'exemple `2001`, l'attente de la fence se fait dans `draw`. Si on lit les entrées avant, elles vieillissent pendant l'attente. En séparant `wait_for_frame` de `draw`, la caméra réagit plus vite, sans rien coûter.

## Les événements

```rust
impl ApplicationHandler for Application {
    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        let Some(engine) = &mut self.engine else { return };
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::Resized(_) => {
                engine.renderer.window_resized();
                engine.window.request_redraw();
            }
            WindowEvent::Focused(false) => engine.world.resource_mut::<Input>().release_all(),
            WindowEvent::KeyboardInput { event, .. } => {
                // La place de la touche, pas la lettre : ZQSD et WASD sont alors les mêmes touches.
                if let PhysicalKey::Code(key) = event.physical_key {
                    engine.world.resource_mut::<Input>().key_event(key, event.state);
                }
            }
            WindowEvent::RedrawRequested => match engine.run_frame() {
                Ok(()) => engine.window.request_redraw(),
                Err(error) => self.stop(event_loop, error),
            },
            _ => {}
        }
    }

    /// Le mouvement brut, sans l'accélération de Windows ni l'arrêt au bord de l'écran.
    fn device_event(&mut self, _: &ActiveEventLoop, _: DeviceId, event: DeviceEvent) {
        if let (Some(engine), DeviceEvent::MouseMotion { delta: (x, y) }) = (&mut self.engine, event) {
            engine.world.resource_mut::<Input>().mouse_moved(Vec2::new(x as f32, y as f32));
        }
    }
}
```

`Resized` ne recrée rien : il note seulement que le swapchain est à refaire, comme dans l'exemple. Windows envoie beaucoup de changements de taille d'affilée.

## Fenêtre réduite

L'exemple cesse de dessiner et attend `Resized`. Pour un jeu, il faut décider si la simulation continue. Le plus simple : elle s'arrête aussi. À la reprise, `MAX_FRAME_TIME` évite de rattraper dix minutes d'un coup.

## Pièges

- **La spirale.** Si simuler un pas prend plus longtemps qu'un pas, chaque frame en demande davantage que la précédente. Le plafond de 250 ms coupe la spirale.
- **Le temps en `f32` depuis le démarrage.** Après quelques heures, il n'a plus assez de précision pour une animation fluide. Garder un `Duration`, et ne convertir que les différences.
- **`ControlFlow::Poll` en plus de `request_redraw`.** Un seul moteur de boucle suffit. Avec la vsync, `request_redraw` à la fin de chaque frame est rythmé par `acquire`.
- **Déplacer la fenêtre.** Windows peut garder la main pendant ce temps. Le plafond le rend invisible pour la simulation.
- **L'ordre des champs d'`Engine`.** Rust les détruit de haut en bas : `renderer` avant `window`.

## Fini quand

- **Tests** : `FrameClock` avec 0, 1 et plusieurs pas, le plafond, la valeur d'interpolation.
- **Exemple `1002`** : une fenêtre ouverte par core. Un carré qui met exactement 4 secondes à traverser l'écran, avec ou sans vsync.
- Déplacer, réduire, agrandir et fermer la fenêtre ne donne aucun message de validation.
