use super::*;

// Global
pub const STICK_THRESHOLD: f32 = 0.707;     // sin & cos component of 45°

// Phosphora
// Aerials
pub const ATTACK_11_AERIAL_FRAME: f32 = 7.0;            // Frame of jab when it transitions to an aerial
pub const ATTACK_AIR_HI_CANCEL_DAMAGE_MUL: f32 = 1.5;   // Damage multiplier on uair when being cancelled into
pub const ATTACK_AIR_N_ADD_SPEED_Y: f32 = 0.2;          // Nair added speed y
pub const ATTACK_AIR_F_ADD_SPEED_Y: f32 = 0.25;         // Fair added speed y
pub const ATTACK_AIR_B_ADD_SPEED_Y: f32 = 0.25;         // Bair added speed y
pub const ATTACK_AIR_HI_ADD_SPEED_Y: f32 = 0.4;         // Uair added speed y
pub const ATTACK_AIR_LW_ADD_SPEED_Y: f32 = 0.3;         // Dair added speed y
pub const ATTACK_AIR_N_ADD_SPEED_Y_JAB: f32 = 0.6;      // Nair added speed y from jab
pub const ATTACK_AIR_F_ADD_SPEED_Y_JAB: f32 = 0.8;      // Fair added speed y from jab
pub const ATTACK_AIR_B_ADD_SPEED_Y_JAB: f32 = 0.8;      // Bair added speed y from jab
pub const ATTACK_AIR_HI_ADD_SPEED_Y_JAB: f32 = 1.2;     // Uair added speed y from jab
pub const ATTACK_AIR_LW_ADD_SPEED_Y_JAB: f32 = 1.0;     // Dair added speed y from jab
// Smash attacks
pub const ATTACK_HI4_CANCEL_POS_Y: f32 = 3.0;           // Height added when up smash is cancelled into up air
pub const ATTACK_HI4_CANCEL_ADD_SPEED_Y: f32 = 0.8;     // Speed y added when up smash cancels into up air
// Side special
pub const SHOT_STALL_END_FRAME: f32 = 25.0;         // Frame of shot anim stall ends on
pub const SHOT_AIR_BRAKE_X: f32 = 0.06;             // Brake on shot stall
pub const SPECIAL_S_BURST_START_FRAME: f32 = 15.0;  // Frame of side b burst starts on
pub const SPECIAL_S_BURST_END_FRAME: f32 = 24.0;    // Frame of side b burst ends on
pub const SPECIAL_S_BURST_SPEED: f32 = 4.0;         // Horizontal speed for side b burst
// Up special
pub const SPECIAL_HI_TRAVEL_MUL: f32 = 0.62;        // Up b travel distance (as a mul of vanilla)
pub const SPECIAL_HI_TRAVEL_FRAME_MUL: f32 = 0.6;   // Up b travel time (as a mul of vanilla)
pub const SPECIAL_HI_CHAIN_STICK: f32 = 0.5;        // Required stick tilt in any direction for an automatic 2nd up b
// Final Smash
pub const FINAL_DASH_SPEED: f32 = 4.0;          // Speed of fs dash
pub const FINAL_DASH_DISTANCE: f32 = 200.0;     // Max distance of the dash
pub const FINAL_DASH_FRAME_LIMIT: i32 = 150;    // Maximum frames dash lasts for
pub const FINAL_DASH_HOLD_FRAME: i32 = 24;      // Frame at which chariot starts moving
pub const FINAL_DASH_MIN_FRAME: i32 = 12;       // Earliest frame dash is cancellable
pub const FINAL_RIDE_Y: f32 = 6.0;              // Position of Phosphora above the chariot
pub const FINAL_CHARIOT_GROUND_Y: f32 = -1.0;   // Position of chariot & horse above ground
pub const FINAL_HORSE_AHEAD: f32 = 30.0;        // How far ahead of the chariot horses run
pub const FINAL_HORSE_SIDE: f32 = 6.0;          // "z" distance each horse is offset by

// Dein
pub const DEIN_TYPE_DIFFUSION: i32 = 0;     // Neutral special: straight, accelerating, no homing
pub const DEIN_TYPE_BIG: i32 = 2;           // Down special: starts from rest, homes for a bit, long-lived
pub const DEIN_ASSIST_AIM_Y: f32 = 6.0;     // Height above an assist or pokemon to aim at
pub const DEIN_BOSS_AIM_Y: f32 = 15.0;      // Height above a boss to aim at
pub const DEIN_MAX_COUNT: i32 = 3;          // Max shot count

// Dein (diffusion)
pub const DEIN_DIFFUSION_LIFE: f32 = 60.0;                  // Life
pub const DEIN_DIFFUSION_HOMING_FRAME: f32 = -1.0;          // Frames to home for
pub const DEIN_DIFFUSION_SPEED_LIMIT: f32 = 2.2;            // Max speed
pub const DEIN_DIFFUSION_ACCEL: f32 = 0.1;                  // Accel
pub const DEIN_DIFFUSION_INIT_SPEED_X: f32 = 1.0;           // Launch x speed when fired straight
pub const DEIN_DIFFUSION_INIT_SPEED_X_ANGLED: f32 = 0.866;  // Launch x speed when angled (cos 30°)
pub const DEIN_DIFFUSION_INIT_SPEED_Y_ANGLED: f32 = 0.5;    // Launch y speed when angled (sin 30°)
pub const DEIN_DIFFUSION_STICK_Y_THRESHOLD: f32 = 0.5;      // Stick y tilt needed to angle the shot up or down
pub const DEIN_DIFFUSION_BOUNCE_RAY_MARGIN: f32 = 2.0;      // Raycheck length
pub const DEIN_DIFFUSION_BOUNCE_PROBE_OFFSET: f32 = 0.5;    // Offset of rays to measure slope with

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
pub const PARAM_GROUND_BRAKE: f32 = 0.11;
pub const PARAM_RUN_ACCEL_MUL: f32 = 0.11;
pub const PARAM_RUN_ACCEL_ADD: f32 = 0.04;
pub const PARAM_RUN_SPEED_MAX: f32 = 1.7;
pub const PARAM_DASH_SPEED: f32 = 2.05;
pub const PARAM_JUMP_INITIAL_Y: f32 = 16.5;
pub const PARAM_JUMP_Y: f32 = 30.0;
pub const PARAM_MINI_JUMP_Y: f32 = 14.5;
pub const PARAM_JUMP_AERIAL_Y: f32 = 34.0;
pub const PARAM_JUMP_SPEED_X: f32 = 0.95;
pub const PARAM_JUMP_SPEED_X_MUL: f32 = 0.8;
pub const PARAM_JUMP_SPEED_X_MAX: f32 = 1.2;
pub const PARAM_JUMP_AERIAL_SPEED_X_MUL: f32 = 1.0;
pub const PARAM_AIR_ACCEL_X_MUL: f32 = 0.06;
pub const PARAM_AIR_ACCEL_X_ADD: f32 = 0.01;
pub const PARAM_AIR_SPEED_X_STABLE: f32 = 1.2;
pub const PARAM_AIR_ACCEL_Y: f32 = 0.08;
pub const PARAM_AIR_SPEED_Y_STABLE: f32 = 1.55;
pub const PARAM_DIVE_SPEED_Y: f32 = 2.48;
pub const PARAM_LANDING_ATTACK_AIR_FRAME_N: f32 = 9.0;
pub const PARAM_LANDING_ATTACK_AIR_FRAME_F: f32 = 8.0;
pub const PARAM_LANDING_ATTACK_AIR_FRAME_B: f32 = 11.0;
pub const PARAM_LANDING_ATTACK_AIR_FRAME_HI: f32 = 12.0;
pub const PARAM_LANDING_ATTACK_AIR_FRAME_LW: f32 = 14.0;
