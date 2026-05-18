// 贪吃蛇游戏 - 使用 Bevy ECS 实现
// 设计理念：数据与渲染分离，ECS 组件驱动

use bevy::prelude::*;

mod pages;
use pages::router::GameState;

// ==================== 全局资源（供子模块引用）====================
#[derive(Resource)]
pub struct ChineseFont(pub Handle<Font>); // 中文字体资源句柄

#[derive(Resource)]
pub struct MenuShown(pub bool); // 标记菜单是否已显示（避免重复创建）

// ==================== 主函数：应用初始化 ====================
fn main() {
    App::new()
        // 配置窗口插件
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Snake Game".to_string(),
                ..default()
            }),
            ..default()
        }))
        // 初始化游戏状态（默认为 Loading）
        .init_state::<GameState>()
        // 注册全局资源
        .init_resource::<pages::game::MoveTick>()
        .insert_resource(pages::game::Score(0))
        .insert_resource(pages::game::MoveTimer(Timer::from_seconds(
            0.15,
            TimerMode::Repeating,
        )))
        .insert_resource(MenuShown(false))
        // 启动时执行的系统
        .add_systems(Startup, (setup_camera, load_chinese_font))
        // ==================== Loading ====================
        .add_systems(OnEnter(GameState::Loading), pages::loading::setup_loading)
        .add_systems(OnExit(GameState::Loading), pages::loading::cleanup_loading)
        .add_systems(
            Update,
            pages::loading::wait_for_font_and_show_menu
                .run_if(in_state(GameState::Loading)),
        )
        // ==================== Menu ====================
        .add_systems(OnEnter(GameState::Menu), pages::menu::setup_menu)
        .add_systems(OnExit(GameState::Menu), pages::menu::cleanup_menu)
        .add_systems(
            Update,
            (
                pages::menu::handle_menu_buttons.run_if(in_state(GameState::Menu)),
                pages::menu::button_hover_effects.run_if(in_state(GameState::Menu)),
            ),
        )
        // ==================== Playing ====================
        .add_systems(OnEnter(GameState::Playing), pages::game::setup_game)
        .add_systems(OnExit(GameState::Playing), pages::game::cleanup_game)
        // 每帧：玩家方向控制
        .add_systems(
            Update,
            pages::game::input_direction_system
                .run_if(in_state(GameState::Playing)),
        )
        // 每帧：tick 移动定时器
        .add_systems(
            Update,
            pages::game::tick_move_timer
                .run_if(in_state(GameState::Playing)),
        )
        // 每 tick：移动管线（按顺序 chain 执行）
        .add_systems(
            Update,
            (
                pages::game::snapshot_positions,
                pages::game::move_system,
                pages::game::snake_follow_system,
                pages::game::collision_system,
                pages::game::eating_system,
                pages::game::spawn_food_system,
                pages::game::sync_positions,
                pages::game::block_render_system,
            )
                .chain()
                .run_if(pages::game::should_move)
                .run_if(in_state(GameState::Playing)),
        )
        // 每帧更新分数 UI
        .add_systems(
            Update,
            pages::game::update_score_display
                .run_if(in_state(GameState::Playing)),
        )
        // ==================== GameOver ====================
        .add_systems(OnEnter(GameState::GameOver), pages::gameover::setup_game_over)
        .add_systems(OnExit(GameState::GameOver), pages::gameover::cleanup_game_over)
        .add_systems(
            Update,
            (
                pages::gameover::handle_gameover_buttons
                    .run_if(in_state(GameState::GameOver)),
                pages::gameover::button_hover_effects
                    .run_if(in_state(GameState::GameOver)),
            ),
        )
        .run();
}

// ==================== 相机 ====================
fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

// ==================== 字体加载 ====================
fn load_chinese_font(asset_server: Res<AssetServer>, mut commands: Commands) {
    let font_handle = asset_server.load("fonts/msyh.ttf");
    commands.insert_resource(ChineseFont(font_handle));
}
