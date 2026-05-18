// 贪吃蛇游戏 - 使用 Bevy 引擎实现
// 核心设计理念：数据与渲染分离，使用位置队列管理蛇的状态

use bevy::prelude::*;
use rand::Rng;

use crate::pages::router::GameState;
mod pages;

// ==================== 游戏常量配置 ====================
const CELL_SIZE: f32 = 25.0; // 每个格子的像素大小
const ARENA_WIDTH: u32 = 30; // 游戏区域宽度（格子数）
const ARENA_HEIGHT: u32 = 20; // 游戏区域高度（格子数）



// ==================== 组件定义（用于标记实体）====================
#[derive(Component)]
struct SnakeHead; // 标记蛇头实体

#[derive(Component)]
struct SnakeSegment; // 标记蛇的身体段实体（包括蛇头）

#[derive(Component)]
struct Food; // 标记食物实体

#[derive(Component)]
struct ScoreText; // 标记分数显示文本实体

// ==================== 资源定义（全局游戏数据）====================
#[derive(Resource)]
struct Score(u32); // 当前分数

#[derive(Resource)]
struct SnakeMoveTimer(Timer); // 蛇移动定时器，控制移动速度

/// 蛇的位置数据（纯数据，不包含实体）
/// 位置队列：索引0是蛇头，索引1+是身体段
/// 这种设计实现了数据与渲染的分离
#[derive(Resource)]
struct SnakePositions(Vec<Vec3>);

/// 蛇的身体段实体列表（与位置队列对应，位置0是蛇头，不在这里）
/// 用于同步位置数据到视觉实体
#[derive(Resource)]
struct SnakeBodyEntities(Vec<Entity>);

#[derive(Resource)]
struct ChineseFont(Handle<Font>); // 中文字体资源句柄

#[derive(Resource)]
struct MenuShown(bool); // 标记菜单是否已显示（避免重复创建）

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
        // 初始化游戏状态（默认为 Menu）
        .init_state::<GameState>()
        // 注册全局资源
        .init_resource::<pages::game::MoveTick>()
        .insert_resource(pages::game::Score(0)) // 初始分数为0
        .insert_resource(pages::game::MoveTimer(Timer::from_seconds(
            0.15,
            TimerMode::Repeating,
        ))) // 每0.15秒移动一次
        .insert_resource(MenuShown(false)) // 菜单未显示
        // 启动时执行的系统
        .add_systems(Startup, (setup_camera, load_chinese_font))
        // 等待字体加载完成后显示菜单
        .add_systems(
            Update,
            pages::loading::wait_for_font_and_show_menu.run_if(in_state(GameState::Loading)),
        )
        // 加载页
        .add_systems(OnEnter(GameState::Loading), pages::loading::setup_loading)
        .add_systems(OnExit(GameState::Loading), pages::loading::cleanup_loading)
        // 开始游戏页
        .add_systems(OnEnter(GameState::Menu), pages::menu::setup_menu)
        .add_systems(OnExit(GameState::Menu), pages::menu::cleanup_menu)


        // 菜单状态的交互系统
        .add_systems(
            Update,
            (
                pages::menu::handle_menu_buttons.run_if(in_state(GameState::Menu)), // 处理按钮点击
                pages::menu::button_hover_effects.run_if(in_state(GameState::Menu)), // 按钮悬停效果
            ),
        )
        // 游戏页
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
                pages::game::sync_positions,
                pages::game::block_render_system,
            )
                .chain()
                .run_if(pages::game::should_move)
                .run_if(in_state(GameState::Playing)),
        )
        // .add_systems(OnEnter(GameState::GameOver), setup_game_over)
        // .add_systems(OnExit(GameState::GameOver), cleanup_game_over)
        // 游戏结束状态的交互系统
        // .add_systems(
        //     Update,
        //     (
        //         handle_restart_button.run_if(in_state(GameState::GameOver)), // 处理重新开始按钮
        //         button_hover_effects_gameover.run_if(in_state(GameState::GameOver)), // 按钮悬停效果
        //     ),
        // )
        .run();
}

// ==================== 相机和字体加载 ====================
/// 创建2D相机
fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

/// 异步加载中文字体（微软雅黑）
fn load_chinese_font(asset_server: Res<AssetServer>, mut commands: Commands) {
    let font_handle = asset_server.load("fonts/msyh.ttf");
    commands.insert_resource(ChineseFont(font_handle));
}




#[derive(Component)]
struct MenuRoot;

#[derive(Component)]
struct StartGameButton;





fn cleanup_menu(mut commands: Commands, query: Query<Entity, With<MenuRoot>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}

// fn setup_game(mut commands: Commands, mut score: ResMut<Score>, chinese_font: Res<ChineseFont>) {
//     let font = chinese_font;
//     score.0 = 0;

//     let snake_x = ARENA_WIDTH as f32 / 2.0;
//     let snake_y = ARENA_HEIGHT as f32 / 2.0;

//     let head_pos = Vec3::new(
//         (snake_x - ARENA_WIDTH as f32 / 2.0) * CELL_SIZE,
//         (snake_y - ARENA_HEIGHT as f32 / 2.0) * CELL_SIZE,
//         1.0,
//     );
    
//     // 蛇头
//     commands.spawn((
//         Sprite {
//             color: Color::srgb(0.2, 0.8, 0.2),
//             custom_size: Some(Vec2::new(CELL_SIZE, CELL_SIZE)),
//             ..default()
//         },
//         Transform::from_translation(head_pos),
//         Visibility::Visible,
//         SnakeHead,
//         SnakeSegment,
//         CurrentDirection(Direction::Right),
//     ));

//     // 初始化蛇的位置历史（只有蛇头）
//     commands.insert_resource(SnakePositions(vec![head_pos]));
//     commands.insert_resource(SnakeBodyEntities(vec![]));

//     spawn_food(&mut commands);

//     commands
//         .spawn(Node {
//             width: Val::Percent(100.0),
//             padding: UiRect::all(Val::Px(10.0)),
//             ..default()
//         })
//         .with_children(|parent| {
//             parent.spawn((
//                 Text::new("分数: 0"),
//                 TextFont {
//                     font: font.0.clone(),
//                     font_size: 30.0,
//                     ..default()
//                 },
//                 TextColor(Color::WHITE),
//                 ScoreText,
//             ));
//         });

//     // Arena border
//     let width = ARENA_WIDTH as f32 * CELL_SIZE + CELL_SIZE;
//     let height = ARENA_HEIGHT as f32 * CELL_SIZE + CELL_SIZE;
//     commands.spawn((
//         Sprite {
//             color: Color::srgb(0.3, 0.3, 0.3),
//             custom_size: Some(Vec2::new(width, height)),
//             ..default()
//         },
//         Transform::from_xyz(0.0, 0.0, -1.0),
//         Visibility::Visible,
//     ));
// }

// fn spawn_food(commands: &mut Commands) {
//     let mut rng = rand::rng();
//     let x = rng.random_range(0..ARENA_WIDTH) as f32;
//     let y = rng.random_range(0..ARENA_HEIGHT) as f32;

//     commands.spawn((
//         Sprite {
//             color: Color::srgb(0.9, 0.2, 0.2),
//             custom_size: Some(Vec2::new(CELL_SIZE * 0.8, CELL_SIZE * 0.8)),
//             ..default()
//         },
//         Transform::from_xyz(
//             (x - ARENA_WIDTH as f32 / 2.0) * CELL_SIZE,
//             (y - ARENA_HEIGHT as f32 / 2.0) * CELL_SIZE,
//             0.0,
//         ),
//         Visibility::Visible,
//         Food,
//     ));
// }

#[derive(Component, Debug)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Component)]
struct CurrentDirection(Direction);

fn handle_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut query: Query<&mut CurrentDirection, With<SnakeHead>>,
) {
    if let Ok(mut direction) = query.single_mut() {
        if keyboard.just_pressed(KeyCode::ArrowUp) || keyboard.just_pressed(KeyCode::KeyW) {
            if !matches!(direction.0, Direction::Down) {
                direction.0 = Direction::Up;
            }
        }
        if keyboard.just_pressed(KeyCode::ArrowDown) || keyboard.just_pressed(KeyCode::KeyS) {
            if !matches!(direction.0, Direction::Up) {
                direction.0 = Direction::Down;
            }
        }
        if keyboard.just_pressed(KeyCode::ArrowLeft) || keyboard.just_pressed(KeyCode::KeyA) {
            if !matches!(direction.0, Direction::Right) {
                direction.0 = Direction::Left;
            }
        }
        if keyboard.just_pressed(KeyCode::ArrowRight) || keyboard.just_pressed(KeyCode::KeyD) {
            if !matches!(direction.0, Direction::Left) {
                direction.0 = Direction::Right;
            }
        }
    }
}

// fn snake_movement_system(
//     time: Res<Time>,
//     mut timer: ResMut<SnakeMoveTimer>,
//     mut commands: Commands,
//     head_query: Query<Entity, With<SnakeHead>>,
//     direction_query: Query<&CurrentDirection, With<SnakeHead>>,
//     mut queries: ParamSet<(
//         Query<&mut Transform, Or<(With<SnakeHead>, With<SnakeSegment>)>>,
//         Query<(Entity, &Transform), With<Food>>,
//     )>,
//     mut snake_positions: ResMut<SnakePositions>,
//     mut snake_body_entities: ResMut<SnakeBodyEntities>,
//     mut score: ResMut<Score>,
//     mut next_state: ResMut<NextState<GameState>>,
// ) {
//     if !timer.0.tick(time.delta()).just_finished() {
//         return;
//     }

//     let Ok(head_entity) = head_query.single() else {
//         return;
//     };
//     let Ok(direction) = direction_query.single() else {
//         return;
//     };

//     // 获取当前蛇头位置
//     let head_pos = snake_positions.0[0];
//     let grid_x = (head_pos.x / CELL_SIZE + ARENA_WIDTH as f32 / 2.0).round();
//     let grid_y = (head_pos.y / CELL_SIZE + ARENA_HEIGHT as f32 / 2.0).round();

//     // 计算新位置
//     let new_grid_x = grid_x
//         + match direction.0 {
//             Direction::Right => 1.0,
//             Direction::Left => -1.0,
//             _ => 0.0,
//         };
//     let new_grid_y = grid_y
//         + match direction.0 {
//             Direction::Up => 1.0,
//             Direction::Down => -1.0,
//             _ => 0.0,
//         };

//     // 世界规则：撞墙判负
//     if new_grid_x < 0.0
//         || new_grid_x >= ARENA_WIDTH as f32
//         || new_grid_y < 0.0
//         || new_grid_y >= ARENA_HEIGHT as f32
//     {
//         next_state.set(GameState::GameOver);
//         return;
//     }

//     let new_pos = Vec3::new(
//         (new_grid_x - ARENA_WIDTH as f32 / 2.0) * CELL_SIZE,
//         (new_grid_y - ARENA_HEIGHT as f32 / 2.0) * CELL_SIZE,
//         1.0,
//     );

//     // 检查是否吃到食物
//     let mut ate_food = false;
//     for (food_entity, food_transform) in queries.p1().iter() {
//         let food_pos = food_transform.translation;
//         if (new_pos.x - food_pos.x).abs() < 1.0 && (new_pos.y - food_pos.y).abs() < 1.0 {
//             commands.entity(food_entity).despawn();
//             spawn_food(&mut commands);
//             score.0 += 10;
//             ate_food = true;
//             break;
//         }
//     }

//     // 检查是否撞到自己（如果没吃到食物，排除蛇尾，因为它会移动）
//     let check_len = if ate_food {
//         snake_positions.0.len()
//     } else {
//         snake_positions.0.len() - 1
//     };

//     for i in 0..check_len {
//         let seg_pos = snake_positions.0[i];
//         if (new_pos.x - seg_pos.x).abs() < 1.0 && (new_pos.y - seg_pos.y).abs() < 1.0 {
//             next_state.set(GameState::GameOver);
//             return;
//         }
//     }

//     // 核心移动逻辑：在队首插入新位置
//     snake_positions.0.insert(0, new_pos);

//     // 如果没吃到食物，移除队尾（保持长度不变）
//     if !ate_food {
//         snake_positions.0.pop();
//     }

//     // 渲染更新：同步所有蛇段的位置到视觉实体
//     // 更新蛇头位置
//     if let Ok(mut transform) = queries.p0().get_mut(head_entity) {
//         transform.translation = snake_positions.0[0];
//     }

//     // 更新身体段位置
//     for (i, entity) in snake_body_entities.0.iter().enumerate() {
//         if i + 1 < snake_positions.0.len() {
//             if let Ok(mut transform) = queries.p0().get_mut(*entity) {
//                 transform.translation = snake_positions.0[i + 1];
//             }
//         }
//     }

//     // 如果吃到食物，创建新的身体段实体
//     if ate_food {
//         let new_seg_pos = *snake_positions.0.last().unwrap();
//         let new_entity = commands
//             .spawn((
//                 Sprite {
//                     color: Color::srgb(0.15, 0.7, 0.15),
//                     custom_size: Some(Vec2::new(CELL_SIZE, CELL_SIZE)),
//                     ..default()
//                 },
//                 Transform::from_translation(new_seg_pos),
//                 Visibility::Visible,
//                 SnakeSegment,
//             ))
//             .id();
//         snake_body_entities.0.push(new_entity);
//     }
// }

fn update_score_display(score: Res<Score>, mut query: Query<&mut Text, With<ScoreText>>) {
    if let Ok(mut text) = query.single_mut() {
        text.0 = format!("分数: {}", score.0);
    }
}



// fn setup_game_over(
//     mut commands: Commands,
//     score: Res<Score>,
//     chinese_font: Option<Res<ChineseFont>>,
// ) {
//     // 如果字体还没加载完成，等待下一帧
//     let Some(font) = chinese_font else {
//         return;
//     };
//     commands
//         .spawn((
//             Node {
//                 width: Val::Percent(100.0),
//                 height: Val::Percent(100.0),
//                 flex_direction: FlexDirection::Column,
//                 align_items: AlignItems::Center,
//                 justify_content: JustifyContent::Center,
//                 ..default()
//             },
//             BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
//         ))
//         .with_children(|parent| {
//             parent.spawn((
//                 Text::new("游戏结束"),
//                 TextFont {
//                     font: font.0.clone(),
//                     font_size: 60.0,
//                     ..default()
//                 },
//                 TextColor(Color::srgb(0.9, 0.2, 0.2)),
//             ));

//             parent.spawn((
//                 Text::new(format!("最终分数: {}", score.0)),
//                 TextFont {
//                     font: font.0.clone(),
//                     font_size: 40.0,
//                     ..default()
//                 },
//                 TextColor(Color::WHITE),
//                 Node {
//                     margin: UiRect::all(Val::Px(20.0)),
//                     ..default()
//                 },
//             ));

//             parent
//                 .spawn((
//                     Button,
//                     Node {
//                         margin: UiRect::all(Val::Px(20.0)),
//                         padding: UiRect::all(Val::Px(15.0)),
//                         border: UiRect::all(Val::Px(2.0)),
//                         ..default()
//                     },
//                     BorderColor::all(Color::srgb(0.2, 0.8, 0.2)),
//                     BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
//                     RestartButton,
//                 ))
//                 .with_children(|button| {
//                     button.spawn((
//                         Text::new("重新开始"),
//                         TextFont {
//                             font: font.0.clone(),
//                             font_size: 35.0,
//                             ..default()
//                         },
//                         TextColor(Color::WHITE),
//                     ));
//                 });
//         });
// }

#[derive(Component)]
struct RestartButton;

fn handle_restart_button(
    mut next_state: ResMut<NextState<GameState>>,
    mut interaction_query: Query<&Interaction, (Changed<Interaction>, With<RestartButton>)>,
) {
    for interaction in &mut interaction_query {
        if *interaction == Interaction::Pressed {
            next_state.set(GameState::Playing);
        }
    }
}

fn button_hover_effects_gameover(
    mut query: Query<(&Interaction, &mut BackgroundColor, &mut BorderColor), With<RestartButton>>,
) {
    for (interaction, mut background, mut border) in &mut query {
        match *interaction {
            Interaction::Pressed => {
                *background = BackgroundColor(Color::srgb(0.25, 0.25, 0.25));
                *border = BorderColor::all(Color::srgb(0.3, 0.9, 0.3));
            }
            Interaction::Hovered => {
                *background = BackgroundColor(Color::srgb(0.2, 0.2, 0.2));
                *border = BorderColor::all(Color::srgb(0.25, 0.85, 0.25));
            }
            Interaction::None => {
                *background = BackgroundColor(Color::srgb(0.15, 0.15, 0.15));
                *border = BorderColor::all(Color::srgb(0.2, 0.8, 0.2));
            }
        }
    }
}

fn cleanup_game_over(mut commands: Commands, query: Query<Entity, With<RestartButton>>) {
    for entity in &query {
        commands.entity(entity).despawn();
    }
}
