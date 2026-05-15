use bevy::prelude::*;

use crate::{ChineseFont, SnakeHead};

// 蛇头标记
#[derive(Component)]
pub struct Snakehead;
// 蛇身标记
#[derive(Component)]
pub struct Snakebody; 
// 玩家控制标记,例如有多个蛇时，由玩家控制的蛇头
#[derive(Component)]
pub struct PlayerControl;
// 块标记，可代表蛇的身体块，或者食物块，或墙体块
#[derive(Component)]
pub struct Block;
// 食物标记
#[derive(Component)]
pub struct Food;
// 世界坐标（格数）
#[derive(Component)]
pub struct Position(i32, i32);
// 移动的方向（上、下、左、右）
#[derive(Component)]
pub enum Direction { Up, Down, Left, Right }
// 速度（每帧移动的格数）
#[derive(Component)]
pub struct Speed(u32);

#[derive(Resource)]
pub struct Score(pub u32);

#[derive(Component)]
pub struct ScoreText;

#[derive(Component)]
pub struct GameArea;

// ==================== 游戏常量配置 ====================
const CELL_SIZE: f32 = 25.0; // 每个格子的像素大小
const ARENA_WIDTH: u32 = 30; // 游戏区域宽度（格子数）
const ARENA_HEIGHT: u32 = 20; // 游戏区域高度（格子数）

pub fn setup_game(mut commands: Commands, mut score: ResMut<Score>, chinese_font: Res<ChineseFont>) {
    let font = chinese_font.0.clone();
    score.0 = 0;

    let head_pos = Vec3::new(
        (ARENA_WIDTH as f32 / 2.0) * CELL_SIZE,
        (ARENA_HEIGHT as f32 / 2.0) * CELL_SIZE,
        1.0,
    );
    
    // 蛇头实体
    commands.spawn((
        SnakeHead,
        Direction::Right,
        Position(ARENA_WIDTH as i32 / 2, ARENA_HEIGHT as i32 / 2),//出生位置在屏幕中间
        Speed(1),//每帧移动一格
    ));
    // 得分文本实体渲染
    commands
        .spawn(Node {
            width: Val::Percent(100.0),
            padding: UiRect::all(Val::Px(10.0)),
            ..default()
        })
        .with_children(|parent| {
            parent.spawn((
                Text::new("分数: 0"),
                TextFont {
                    font: font.clone().into(),
                    font_size: FontSize::Px(30.0.into()),
                    ..default()
                },
                TextColor(Color::WHITE),
                ScoreText,
            ));
        });

    // 游戏区域实体
    let width = ARENA_WIDTH as f32 * CELL_SIZE + CELL_SIZE;
    let height = ARENA_HEIGHT as f32 * CELL_SIZE + CELL_SIZE;
    commands.spawn((
        GameArea,
        Sprite {
            color: Color::srgb(0.3, 0.3, 0.3),
            custom_size: Some(Vec2::new(width, height)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, -1.0),
        Visibility::Visible,
    ));
}

pub fn cleanup_game(
    mut commands: Commands,
    query: Query<
        Entity,
        Or<(
            With<SnakeHead>,
            With<Food>,
            With<ScoreText>,
            With<GameArea>,
        )>,
    >,
) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}


pub  fn snake_mobile_system(){

}