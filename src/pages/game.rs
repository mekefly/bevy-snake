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
pub struct Block {
    pub color: Color,
}
// 食物标记
#[derive(Component)]
pub struct Food;
// 世界坐标（格数）
#[derive(Component, Clone)]
pub struct Position(pub i32, pub i32);
// 上一步的位置（用于蛇身跟随）
#[derive(Component)]
pub struct PreviousPosition(pub i32, pub i32);
// 跟随目标（蛇身用：Position = 目标.PreviousPosition）
#[derive(Component)]
pub struct Follow(pub Entity);
// 移动的方向（上、下、左、右）
#[derive(Component)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}
// 速度（每帧移动的格数）
#[derive(Component)]
pub struct Speed(u32);
// 无限世界标记：穿墙后从另一侧出现
#[derive(Component)]
pub struct WrapWorld;

#[derive(Resource)]
pub struct Score(pub u32);

#[derive(Component)]
pub struct ScoreText;

#[derive(Component)]
pub struct GameArea;

// ==================== 移动定时器 ====================
/// 控制蛇的移动频率
#[derive(Resource)]
pub struct MoveTimer(pub Timer);

/// 每帧由 tick_move_timer 设置，供 run_if 只读检查
#[derive(Resource, Default)]
pub struct MoveTick(pub bool);

// ==================== 游戏常量配置 ====================
const CELL_SIZE: f32 = 25.0; // 每个格子的像素大小
const GRID_SIZE: u32 = 2; // 网格线宽度
const ARENA_WIDTH: u32 = 30; // 游戏区域宽度（格子数）
const ARENA_HEIGHT: u32 = 20; // 游戏区域高度（格子数）

/// 网格坐标 → 世界坐标（像素位置）
pub fn grid_to_world(gx: i32, gy: i32) -> Vec3 {
    let x = (gx as f32 - ARENA_WIDTH as f32 / 2.0) * CELL_SIZE + CELL_SIZE / 2.0;
    let y = (gy as f32 - ARENA_HEIGHT as f32 / 2.0) * CELL_SIZE + CELL_SIZE / 2.0;
    Vec3::new(x, y, 0.0)
}

pub fn setup_game(
    mut commands: Commands,
    mut score: ResMut<Score>,
    chinese_font: Res<ChineseFont>,
) {
    let font = chinese_font.0.clone();
    score.0 = 0;

    let head_pos = Vec3::new(
        (ARENA_WIDTH as f32 / 2.0) * CELL_SIZE,
        (ARENA_HEIGHT as f32 / 2.0) * CELL_SIZE,
        1.0,
    );

    // 蛇头实体 — 数据层只放逻辑组件，渲染由 block_render_system 自动创建
    let head_pos = Position(ARENA_WIDTH as i32 / 2, ARENA_HEIGHT as i32 / 2);
    commands.spawn((
        SnakeHead,
        PlayerControl, // 玩家控制标记
        WrapWorld, // 无限画布模式：穿墙后从另一侧出现
        Block {
            color: Color::srgb(0.2, 0.8, 0.2),
        }, // 绿色蛇头
        Direction::Right,
        head_pos.clone(),
        PreviousPosition(head_pos.0, head_pos.1), // 初始与 Position 一致
        Speed(1),                                 // 每 tick 移动 1 格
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
    let width = ARENA_WIDTH as f32 * CELL_SIZE + GRID_SIZE as f32 / 2.0;
    let height = ARENA_HEIGHT as f32 * CELL_SIZE + GRID_SIZE as f32 / 2.0;
    //游戏区底色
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
    // 绘制网格
    create_grid(&mut commands);
}
fn create_grid(commands: &mut Commands) {
    let game_area_width = ARENA_WIDTH as f32 * CELL_SIZE;
    let game_area_height = ARENA_HEIGHT as f32 * CELL_SIZE;

    // 绘制垂直线
    for x in 0..=ARENA_WIDTH {
        //默认出生点在中心,所以要减width / 2.0
        let x_pos = x as f32 * CELL_SIZE - game_area_width / 2.0;

        commands.spawn((
            Sprite {
                color: Color::srgb(0.5, 0.5, 0.5), // 灰色网格线
                custom_size: Some(Vec2::new(
                    GRID_SIZE as f32,
                    game_area_height + GRID_SIZE as f32,
                )),
                ..default()
            },
            Transform::from_xyz(x_pos, 0.0, -0.9),
            Visibility::Visible,
        ));
    }

    // 绘制水平线
    for y in 0..=ARENA_HEIGHT {
        let y_pos = y as f32 * CELL_SIZE - game_area_height / 2.0;
        commands.spawn((
            Sprite {
                color: Color::srgb(0.5, 0.5, 0.5), // 灰色网格线
                custom_size: Some(Vec2::new(
                    game_area_width + GRID_SIZE as f32,
                    GRID_SIZE as f32,
                )),
                ..default()
            },
            Transform::from_xyz(0.0, y_pos, -0.9),
            Visibility::Visible,
        ));
    }
}

pub fn cleanup_game(
    mut commands: Commands,
    query: Query<
        Entity,
        Or<(
            With<SnakeHead>,
            With<Snakebody>,
            With<Block>,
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

// ==================== 数据驱动渲染系统 ====================

/// 网格坐标 → 像素世界坐标（像素位置）
/// 用于 block_render_system 和 sync_positions 两个系统
/// 当新 Position 出现时自动计算初始位置
/// 当 Position 变化时自动同步

/// 系统1：Block 组件 → Sprite 自动渲染
/// Added<Block>:   自动插入 Sprite + Transform + Visibility
/// Changed<Block>: 自动更新 Sprite.color
/// Removed<Block>: 自动移除渲染组件（Sprite + Transform + Visibility）
pub fn block_render_system(
    mut commands: Commands,
    mut removed_blocks: RemovedComponents<Block>,
    mut query: Query<(Entity, &Block, Option<&Position>), Or<(Added<Block>, Changed<Block>)>>,
) {
    // 1. Block 被移除 → 删除对应的渲染组件，保留数据组件
    for entity in removed_blocks.read() {
        commands
            .entity(entity)
            .remove::<(Sprite, Transform, Visibility)>();
    }

    // 2. Block 被添加或修改 → 创建或更新渲染组件
    for (entity, block, position) in &mut query {
        let translation = position
            .map(|p| grid_to_world(p.0, p.1))
            .unwrap_or(Vec3::ZERO);

        commands.entity(entity).insert((
            Sprite {
                color: block.color,
                custom_size: Some(Vec2::new(
                    CELL_SIZE - GRID_SIZE as f32 / 2.0,
                    CELL_SIZE - GRID_SIZE as f32 / 2.0,
                )),
                ..default()
            },
            Transform::from_translation(translation),
            Visibility::Visible,
        ));
    }
}

/// 系统2：Position → Transform 同步
/// 当 Position 数据变化时，自动更新对应的 Transform.translation
pub fn sync_positions(mut query: Query<(&Position, &mut Transform)>) {
    for (pos, mut transform) in &mut query {
        transform.translation = grid_to_world(pos.0, pos.1);
    }
}

// ==================== 移动系统 ====================

/// 每帧：tick 定时器，设置 MoveTick 标志
pub fn tick_move_timer(time: Res<Time>, mut timer: ResMut<MoveTimer>, mut tick: ResMut<MoveTick>) {
    tick.0 = timer.0.tick(time.delta()).just_finished();
}

/// run_if 条件：只读检查 MoveTick 标志
pub fn should_move(tick: Res<MoveTick>) -> bool {
    tick.0
}

/// 系统3：玩家方向控制
/// 查询被标记为 PlayerControl 且有 Direction 的实体
/// 根据键盘输入修改其 Direction，不关心移动
pub fn input_direction_system(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut Direction, (With<PlayerControl>, With<SnakeHead>)>,
) {
    for mut dir in &mut query {
        let new_dir = if keyboard.just_pressed(KeyCode::ArrowUp)
            || keyboard.just_pressed(KeyCode::KeyW)
        {
            Some(Direction::Up)
        } else if keyboard.just_pressed(KeyCode::ArrowDown) || keyboard.just_pressed(KeyCode::KeyS)
        {
            Some(Direction::Down)
        } else if keyboard.just_pressed(KeyCode::ArrowLeft) || keyboard.just_pressed(KeyCode::KeyA)
        {
            Some(Direction::Left)
        } else if keyboard.just_pressed(KeyCode::ArrowRight) || keyboard.just_pressed(KeyCode::KeyD)
        {
            Some(Direction::Right)
        } else {
            None
        };

        // 不能 180° 掉头
        if let Some(new_dir) = new_dir {
            if !is_opposite(&dir, &new_dir) {
                *dir = new_dir;
            }
        }
    }
}

fn is_opposite(a: &Direction, b: &Direction) -> bool {
    matches!(
        (a, b),
        (Direction::Up, Direction::Down)
            | (Direction::Down, Direction::Up)
            | (Direction::Left, Direction::Right)
            | (Direction::Right, Direction::Left)
    )
}

/// 系统4：通用移动规则
/// 任何同时有 Position + Direction + Speed 的实体，都会按方向和速度移动
/// 如果还有 WrapWorld 标记，在边界处穿墙（从另一侧出现）
/// 如果没有 WrapWorld，则不处理边界——由未来的碰撞系统决定行为
pub fn move_system(
    mut query: Query<(Entity, &Direction, &Speed, &mut Position)>,
    wrap_query: Query<(), With<WrapWorld>>,
) {
    for (entity, dir, speed, mut pos) in &mut query {
        let step = speed.0 as i32;
        match dir {
            Direction::Right => pos.0 += step,
            Direction::Left => pos.0 -= step,
            Direction::Up => pos.1 += step,
            Direction::Down => pos.1 -= step,
        }

        // 无限世界：穿墙后从另一侧出现
        if wrap_query.contains(entity) {
            pos.0 = pos.0.rem_euclid(ARENA_WIDTH as i32);
            pos.1 = pos.1.rem_euclid(ARENA_HEIGHT as i32);
        }
        // 有限世界：不做任何事，由未来的碰撞系统处理撞墙结束游戏
    }
}

/// 系统5：位置快照
/// 将当前 Position 保存到 PreviousPosition
/// 用于蛇身跟随——Follow 实体读取前一段的快照
pub fn snapshot_positions(mut query: Query<(&Position, &mut PreviousPosition)>) {
    for (pos, mut prev) in &mut query {
        prev.0 = pos.0;
        prev.1 = pos.1;
    }
}

/// 系统6：蛇身跟随
/// 任何有 Follow 的实体，其 Position 被设置为其目标的 PreviousPosition
/// 这样蛇身会跟随前一段的轨迹，形成完美的链条
pub fn snake_follow_system(
    mut bodies: Query<(&mut Position, &Follow)>,
    prev_positions: Query<&PreviousPosition>,
) {
    for (mut pos, follow) in &mut bodies {
        if let Ok(prev) = prev_positions.get(follow.0) {
            pos.0 = prev.0;
            pos.1 = prev.1;
        }
    }
}
