use bevy::prelude::*;

use crate::{ChineseFont, MenuShown, pages::router::GameState};

#[derive(Component, Clone, Default)]
pub struct Loading;
pub fn setup_loading(mut commands: Commands) {
    commands.spawn_scene(bsn! {
        (
            Text("loading...")
            TextFont {
                font_size: FontSize::Px(60.0),
            }
            TextColor(Color::srgb(0.2, 0.8, 0.2))
            Loading
        )
    });
}
pub fn cleanup_loading(mut commands: Commands, query: Query<Entity, With<Loading>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

/// 等待字体加载完成后显示菜单
///
/// 由于字体加载是异步的，需要在字体就绪后才能创建UI
/// 这个系统会在每一帧检查字体是否加载完成
pub fn wait_for_font_and_show_menu(
    fonts: Res<Assets<Font>>,               // 字体资源集合
    chinese_font: Option<Res<ChineseFont>>, // 中文字体句柄（可能未加载）
    _menu_shown: ResMut<MenuShown>,         // 菜单显示标记

    mut next_state: ResMut<NextState<GameState>>,
) {
    // 检查字体是否已加载完成
    let Some(ref font_res) = chinese_font else {
        return;
    };
    if fonts.get(&font_res.0).is_none() {
        return;
    }
    // 开发模式下跳过字体检查，直接进入目标页面以加快开发迭代
    #[cfg(debug_assertions)]
    {
        next_state.set(GameState::Playing);
        return;
    }
    #[cfg(not(debug_assertions))]
    {
        next_state.set(GameState::Menu);
    }
}
