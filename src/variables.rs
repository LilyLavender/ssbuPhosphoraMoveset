use super::*;

// Global
pub const STICK_THRESHOLD: f32 = 0.707;     // sin & cos component of 45°

// Phosphora
pub const ATTACK_11_AERIAL_FRAME: f32 = 7.0;            // Frame of jab when it transitions to an aerial
pub const ATTACK_HI4_CANCEL_POS_Y: f32 = 3.0;           // Height added when up smash is cancelled into up air
pub const ATTACK_HI4_CANCEL_ADD_SPEED_Y: f32 = 0.8;     // Speed y added when up smash cancels into up air
pub const ATTACK_AIR_HI_CANCEL_DAMAGE_MUL: f32 = 1.5;   // Damage multiplier on uair when being cancelled into
pub const ATTACK_AIR_N_ADD_SPEED_Y: f32 = 0.6;          // Nair added speed y
pub const ATTACK_AIR_F_ADD_SPEED_Y: f32 = 0.8;          // Fair added speed y
pub const ATTACK_AIR_B_ADD_SPEED_Y: f32 = 0.8;          // Bair added speed y
pub const ATTACK_AIR_HI_ADD_SPEED_Y: f32 = 1.2;         // Uair added speed y
pub const ATTACK_AIR_LW_ADD_SPEED_Y: f32 = 1.0;         // Dair added speed y

// Dein
pub const SPECIAL_N_COOLDOWN: i32 = 300;
pub const SPECIAL_S_COOLDOWN: i32 = 400;
pub const SPECIAL_LW_COOLDOWN: i32 = 600;
pub const DEIN_TYPE_DIFFUSION: i32 = 0;     // Neutral special: straight, accelerating, no homing
pub const DEIN_TYPE_SPEAD: i32 = 1;         // Side special: fast, aimed at the nearest fighter on launch
pub const DEIN_TYPE_BIG: i32 = 2;           // Down special: starts from rest, homes for a bit, long-lived

// Dein (diffusion)
pub const DEIN_DIFFUSION_LIFE: f32 = 60.0;                  // Life
pub const DEIN_DIFFUSION_HOMING_FRAME: f32 = -1.0;          // Frames to home for
pub const DEIN_DIFFUSION_SPEED_LIMIT: f32 = 2.2;            // Max speed
pub const DEIN_DIFFUSION_ACCEL: f32 = 0.1;                  // Accel
pub const DEIN_DIFFUSION_INIT_SPEED_X: f32 = 1.0;           // Launch x speed when fired straight
pub const DEIN_DIFFUSION_INIT_SPEED_X_ANGLED: f32 = 0.866;  // Launch x speed when angled (cos 30°)
pub const DEIN_DIFFUSION_INIT_SPEED_Y_ANGLED: f32 = 0.5;    // Launch y speed when angled (sin 30°)
pub const DEIN_DIFFUSION_STICK_Y_THRESHOLD: f32 = 0.5;      // Stick y tilt needed to angle the shot up or down

// Dein (spead)
pub const DEIN_SPEAD_LIFE: f32 = 50.0;                      // Life
pub const DEIN_SPEAD_HOMING_FRAME: f32 = 2.0;               // Frames to home for
pub const DEIN_SPEAD_SPEED_LIMIT: f32 = 3.6;                // Max speed
pub const DEIN_SPEAD_INIT_SPEED_X: f32 = 3.6;               // Speed

// Dein (big)
pub const DEIN_BIG_LIFE: f32 = 180.0;                       // Life
pub const DEIN_BIG_HOMING_FRAME: f32 = 30.0;                // Frames to home for
pub const DEIN_BIG_SPEED_LIMIT: f32 = 3.6;                  // Max speed
pub const DEIN_BIG_ACCEL: f32 = 0.033;                      // Accel

// Params
pub const PARAM_WALK_ACCEL_MUL: f32 = 0.15;
pub const PARAM_WALK_ACCEL_ADD: f32 = 0.11;
pub const PARAM_WALK_SPEED_MAX: f32 = 1.05;
pub const PARAM_WALK_MIDDLE_RATIO: f32 = 0.35;
pub const PARAM_GROUND_BRAKE: f32 = 0.13;
pub const PARAM_RUN_ACCEL_MUL: f32 = 0.11;
pub const PARAM_RUN_ACCEL_ADD: f32 = 0.04;
pub const PARAM_RUN_SPEED_MAX: f32 = 1.55;
pub const PARAM_DASH_SPEED: f32 = 1.9;
pub const PARAM_JUMP_INITIAL_Y: f32 = 18.2655;
pub const PARAM_JUMP_Y: f32 = 33.21;
pub const PARAM_MINI_JUMP_Y: f32 = 16.02;
pub const PARAM_JUMP_AERIAL_Y: f32 = 33.21;
pub const PARAM_JUMP_SPEED_X: f32 = 0.95;
pub const PARAM_JUMP_SPEED_X_MUL: f32 = 0.8;
pub const PARAM_JUMP_SPEED_X_MAX: f32 = 1.2;
pub const PARAM_JUMP_AERIAL_SPEED_X_MUL: f32 = 1.0;
pub const PARAM_AIR_SPEED_Y_STABLE: f32 = 1.1;
pub const PARAM_DIVE_SPEED_Y: f32 = 2.064;
