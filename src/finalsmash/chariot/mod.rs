use super::*;

const HORSE_MOTS: [&str; 2] = ["final_attack_r", "final_attack_l"];

// HELPERS
// Rotate article to face the proper direction every frame
unsafe fn zelda_final_article_face(boma: *mut BattleObjectModuleAccessor, owner_boma: *mut BattleObjectModuleAccessor) {
    // Set facing
    let lr = PostureModule::lr(owner_boma);
    PostureModule::set_lr(boma, lr);

    // Don't animate if dash hasn't started yet
    let standing = WorkModule::get_int(owner_boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_INT_FINAL_DASH_FRAME) < FINAL_DASH_HOLD_FRAME;
    MotionModule::set_rate(boma, if standing { 0.0 } else { 1.0 });

    // rot
    ModelModule::set_joint_rotate(boma, Hash40::new("rot"), &Vector3f { x: 0.0, y: 90.0 * lr, z: 0.0 }, smash::app::MotionNodeRotateCompose { _address: *MOTION_NODE_ROTATE_COMPOSE_AFTER as u8 }, smash::app::MotionNodeRotateOrder { _address: *MOTION_NODE_ROTATE_ORDER_XYZ as u8 });
}

// Owner boma for chariot or horse
unsafe fn zelda_boma(weapon: &mut L2CWeaponCommon) -> *mut BattleObjectModuleAccessor {
    sv_battle_object::module_accessor(WorkModule::get_int(weapon.module_accessor, *WEAPON_INSTANCE_WORK_ID_INT_LINK_OWNER) as u32)
}

// Move chariot underneath Phosphora
unsafe fn zelda_chariot_follow(weapon: &mut L2CWeaponCommon) {
    let boma = weapon.module_accessor;
    let owner_boma = zelda_boma(weapon);
    zelda_final_article_face(boma, owner_boma);
    ModelModule::set_joint_translate(boma, Hash40::new("trans"), &Vector3f { x: 0.0, y: FINAL_CHARIOT_GROUND_Y - FINAL_RIDE_Y, z: 0.0 }, false, false);
}

// Move horse underneath & to proper side
unsafe fn zelda_horse_follow(weapon: &mut L2CWeaponCommon) {
    let boma = weapon.module_accessor;
    let owner_boma = zelda_boma(weapon);
    let lr = PostureModule::lr(owner_boma);
    let side = if WorkModule::get_int(boma, *WEAPON_INSTANCE_WORK_ID_INT_INIT_LIFE) == 0 { 1.0 } else { -1.0 };
    zelda_final_article_face(boma, owner_boma);
    ModelModule::set_joint_translate(boma, Hash40::new("trans"), &Vector3f { x: FINAL_HORSE_AHEAD * lr, y: FINAL_CHARIOT_GROUND_Y - FINAL_RIDE_Y, z: FINAL_HORSE_SIDE * side * lr }, false, false);
}

// STATUS
unsafe extern "C" fn zelda_final_article_pre(weapon: &mut L2CWeaponCommon) -> L2CValue {
    StatusModule::init_settings(
        weapon.module_accessor,
        smash::app::SituationKind(*SITUATION_KIND_AIR),
        *WEAPON_KINETIC_TYPE_NONE,
        GROUND_CORRECT_KIND_NONE.into(),
        smash::app::GroundCliffCheckKind(0),
        false,
        WEAPON_STATUS_WORK_KEEP_FLAG_NONE_FLAG.into(),
        *WEAPON_STATUS_WORK_KEEP_FLAG_NONE_INT,
        WEAPON_STATUS_WORK_KEEP_FLAG_NONE_FLOAT.into(),
        0
    );
    0.into()
}

unsafe extern "C" fn zelda_final_article_end(_weapon: &mut L2CWeaponCommon) -> L2CValue {
    0.into()
}

unsafe extern "C" fn zelda_chariot_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    MotionModule::change_motion(weapon.module_accessor, Hash40::new("final_attack"), 0.0, 1.0, false, 0.0, false, false);
    zelda_chariot_follow(weapon);
    weapon.fastshift(L2CValue::Ptr(zelda_chariot_main_loop as *const () as _))
}

unsafe extern "C" fn zelda_chariot_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    zelda_chariot_follow(weapon);
    0.into()
}

unsafe extern "C" fn zelda_horse_main(weapon: &mut L2CWeaponCommon) -> L2CValue {
    let boma = weapon.module_accessor;
    let owner_boma = zelda_boma(weapon);
    let side = WorkModule::get_int(owner_boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_INT_FINAL_HORSE_SIDE);
    WorkModule::set_int(boma, side, *WEAPON_INSTANCE_WORK_ID_INT_INIT_LIFE);
    MotionModule::change_motion(boma, Hash40::new(HORSE_MOTS[side as usize]), 0.0, 1.0, false, 0.0, false, false);
    zelda_horse_follow(weapon);
    weapon.fastshift(L2CValue::Ptr(zelda_horse_main_loop as *const () as _))
}

unsafe extern "C" fn zelda_horse_main_loop(weapon: &mut L2CWeaponCommon) -> L2CValue {
    zelda_horse_follow(weapon);
    0.into()
}

unsafe extern "C" fn zelda_chariot_exec(weapon: &mut L2CWeaponCommon) -> L2CValue {
    zelda_chariot_follow(weapon);
    0.into()
}
unsafe extern "C" fn zelda_horse_exec(weapon: &mut L2CWeaponCommon) -> L2CValue {
    zelda_horse_follow(weapon);
    0.into()
}

// ACMD
unsafe extern "C" fn blank_acmd(_agent: &mut L2CAgentBase) {}

pub fn install() {
    Agent::new("phosphora_chariot")
        .status(Pre, *WEAPON_PIT_CHARIOT_STATUS_KIND_FINAL, zelda_final_article_pre)
        .status(Main, *WEAPON_PIT_CHARIOT_STATUS_KIND_FINAL, zelda_chariot_main)
        .status(End, *WEAPON_PIT_CHARIOT_STATUS_KIND_FINAL, zelda_final_article_end)
        .status(Exec, *WEAPON_PIT_CHARIOT_STATUS_KIND_FINAL, zelda_chariot_exec)
        .status(ExecStop, *WEAPON_PIT_CHARIOT_STATUS_KIND_FINAL, zelda_chariot_exec)
        .game_acmd("game_finalattack", blank_acmd, Default)
        .effect_acmd("effect_finalattack", blank_acmd, Default)
        .sound_acmd("sound_finalattack", blank_acmd, Default)
        .install();
    Agent::new("phosphora_horse")
        .status(Pre, *WEAPON_PIT_HORSE_STATUS_KIND_FINAL, zelda_final_article_pre)
        .status(Main, *WEAPON_PIT_HORSE_STATUS_KIND_FINAL, zelda_horse_main)
        .status(End, *WEAPON_PIT_HORSE_STATUS_KIND_FINAL, zelda_final_article_end)
        .status(Exec, *WEAPON_PIT_HORSE_STATUS_KIND_FINAL, zelda_horse_exec)
        .status(ExecStop, *WEAPON_PIT_HORSE_STATUS_KIND_FINAL, zelda_horse_exec)
        .game_acmd("game_finalattack", blank_acmd, Default)
        .effect_acmd("effect_finalattack", blank_acmd, Default)
        .sound_acmd("sound_finalattack", blank_acmd, Default)
        .install();
}
