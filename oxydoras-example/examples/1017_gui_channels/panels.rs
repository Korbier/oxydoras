use oxydoras_core::rendering::debug::imgui::Condition;
use oxydoras_core::rendering::debug::{CommandSender, StatsPanel, Ui, ValueReader};
use oxydoras_core::scene::SceneView;

/// Ce que le jeu montre aux panneaux. La `SceneView` ne contient que ce qui se dessine : elle ne connaît pas ces nombres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BallStatus {
    pub bounces: u32,
    /// La part de la vitesse gardée à chaque rebond.
    pub bounciness: f32,
}

/// Ce que les panneaux peuvent demander au jeu.
#[derive(Debug)]
pub enum BallCommand {
    Throw,
    SetBounciness(f32),
}

/// La fonction à donner à `GuiPass::new`.
pub fn panels(mut status: ValueReader<BallStatus>, commands: CommandSender<BallCommand>) -> impl FnMut(&Ui, &SceneView) {
    let mut stats = StatsPanel::default();

    move |ui, view| {
        stats.show(ui, view);
        let status = status.latest();
        ui.window("Balle").position([20.0, 20.0], Condition::FirstUseEver).size([330.0, 110.0], Condition::FirstUseEver).build(|| {
            ui.text(format!("Rebonds : {}", status.bounces));
            // Une copie : la vraie valeur est dans le jeu, qui la renverra une fois changée.
            let mut bounciness = status.bounciness;
            if ui.slider("élasticité", &mut bounciness, 0.0, 0.95) {
                commands.send(BallCommand::SetBounciness(bounciness));
            }
            if ui.button("Lancer la balle") {
                commands.send(BallCommand::Throw);
            }
        });
    }
}
