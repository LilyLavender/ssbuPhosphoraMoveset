use super::*;

pub mod chariot;

// STATUS
unsafe extern "C" fn zelda_final_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    smashline::original_status(Main, fighter, *FIGHTER_STATUS_KIND_FINAL)(fighter);
    fighter.sub_shift_status_main(L2CValue::Ptr(zelda_final_main_loop as *const () as _))
}

unsafe extern "C" fn zelda_final_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    if MotionModule::is_end(fighter.module_accessor) {
        fighter.change_status(FIGHTER_ZELDA_STATUS_KIND_FINAL_LOOP.into(), false.into());
    }
    0.into()
}

unsafe extern "C" fn zelda_finalloop_main(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;

    // Vars
    HitModule::set_whole(boma, smash::app::HitStatus(*HIT_STATUS_XLU), 0);
    WorkModule::off_flag(boma, *FIGHTER_INSTANCE_WORK_ID_FLAG_NO_DEAD);
    WorkModule::set_int(boma, 0, FIGHTER_ZELDA_INSTANCE_WORK_ID_INT_FINAL_DASH_FRAME);
    WorkModule::set_float(boma, PostureModule::pos_x(boma), FIGHTER_ZELDA_INSTANCE_WORK_ID_FLOAT_FINAL_DASH_START_X);

    // Kinetics & mot
    if StatusModule::situation_kind(boma) == *SITUATION_KIND_GROUND {
        StatusModule::set_situation_kind(boma, smash::app::SituationKind(*SITUATION_KIND_AIR), true);
        PostureModule::add_pos(boma, &Vector3f { x: 0.0, y: FINAL_RIDE_Y, z: 0.0 });
    }
    GroundModule::correct(boma, smash::app::GroundCorrectKind(*GROUND_CORRECT_KIND_AIR));
    KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_MOTION_AIR);
    KineticModule::unable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    sv_kinetic_energy!(set_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_MOTION, 0.0, 0.0);
    MotionModule::change_motion(boma, Hash40::new("final_loop"), 0.0, 1.0, false, 0.0, false, false);

    // Generate articles
    ArticleModule::generate_article(boma, FIGHTER_ZELDA_GENERATE_ARTICLE_CHARIOT, false, -1);
    for side in 0..2 {
        WorkModule::set_int(boma, side, FIGHTER_ZELDA_INSTANCE_WORK_ID_INT_FINAL_HORSE_SIDE);
        ArticleModule::generate_article(boma, FIGHTER_ZELDA_GENERATE_ARTICLE_HORSE, false, -1);
    }

    fighter.sub_shift_status_main(L2CValue::Ptr(zelda_finalloop_main_loop as *const () as _))
}

unsafe extern "C" fn zelda_finalloop_main_loop(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;

    // Handle frames
    KineticModule::unable_energy(boma, *FIGHTER_KINETIC_ENERGY_ID_GRAVITY);
    WorkModule::inc_int(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_INT_FINAL_DASH_FRAME);
    let dash_frame = WorkModule::get_int(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_INT_FINAL_DASH_FRAME) - FINAL_DASH_HOLD_FRAME;
    
    // Set speed
    let speed = if dash_frame < 0 { 0.0 } else { FINAL_DASH_SPEED * PostureModule::lr(boma) };
    sv_kinetic_energy!(set_speed, fighter, *FIGHTER_KINETIC_ENERGY_ID_MOTION, speed, 0.0);
    
    // Trans to end if max distance, max frame, or player stopped
    let stop = dash_frame >= FINAL_DASH_MIN_FRAME && ControlModule::check_button_trigger(boma, *CONTROL_PAD_BUTTON_SPECIAL);
    let travelled = (PostureModule::pos_x(boma) - WorkModule::get_float(boma, FIGHTER_ZELDA_INSTANCE_WORK_ID_FLOAT_FINAL_DASH_START_X)).abs();
    if travelled >= FINAL_DASH_DISTANCE
    || dash_frame >= FINAL_DASH_FRAME_LIMIT
    || stop {
        fighter.change_status(FIGHTER_ZELDA_STATUS_KIND_FINAL_END.into(), false.into());
    }

    0.into()
}

unsafe extern "C" fn zelda_finalloop_end(fighter: &mut L2CFighterCommon) -> L2CValue {
    let boma = fighter.module_accessor;
    ArticleModule::remove_exist(boma, FIGHTER_ZELDA_GENERATE_ARTICLE_HORSE, smash::app::ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL));
    ArticleModule::remove_exist(boma, FIGHTER_ZELDA_GENERATE_ARTICLE_CHARIOT, smash::app::ArticleOperationTarget(*ARTICLE_OPE_TARGET_ALL));
    AttackModule::clear_all(boma);
    macros::EFFECT(fighter, Hash40::new("phosphora_teleport_out"), Hash40::new("top"), 0, 2, 0, 0, 0, 0, 3.0, 0, 0, 0, 0, 0, 0, false);
    macros::EFFECT(fighter, Hash40::new("phosphora_teleport_out"), Hash40::new("top"), 0, 6, 30, 0, 0, 0, 3.0, 0, 0, 0, 0, 0, 0, false);
    KineticModule::clear_speed_all(boma);
    KineticModule::change_kinetic(boma, *FIGHTER_KINETIC_TYPE_RESET);

    if fighter.global_table[STATUS_KIND].get_i32() != *FIGHTER_ZELDA_STATUS_KIND_FINAL_END {
        return smashline::original_status(End, fighter, *FIGHTER_ZELDA_STATUS_KIND_FINAL_END)(fighter);
    }
    0.into()
}

// ACMD
unsafe extern "C" fn zelda_game_finalstart(agent: &mut L2CAgentBase) {
    macros::FT_MOTION_RATE(agent, 2.0);
    if macros::is_excute(agent) {
        macros::SLOW_OPPONENT(agent, 4.0, 45.0);
        macros::FT_SET_FINAL_FEAR_FACE(agent, 60);
        macros::CAM_ZOOM_IN_arg5(agent, 3.0, 0.0, PostureModule::scale(agent.module_accessor) * 2.0, 0.0, 0.0);
        macros::FT_START_CUTIN(agent);
    }
    frame(agent.lua_state_agent, 12.0);
    if macros::is_excute(agent) {
        macros::CAM_ZOOM_OUT(agent);
    }
}

unsafe extern "C" fn zelda_effect_finalstart(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        EffectModule::req_screen(agent.module_accessor, Hash40::new("bg_zelda_final"), false, false, false);
    }
    frame(agent.lua_state_agent, 10.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FLW_UNSYNC_VIS(agent, Hash40::new("phosphora_teleport_out"), Hash40::new("top"), 0, 8, 0, 0, 0, 0, 1, false);
        EffectModule::enable_sync_init_pos_last(agent.module_accessor);
    }
}

unsafe extern "C" fn zelda_sound_finalstart(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("vc_zelda_final01"));
    }
    frame(agent.lua_state_agent, 2.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_zelda_final01"));
    }
    frame(agent.lua_state_agent, 10.0);
    if macros::is_excute(agent) {
        macros::PLAY_SE(agent, Hash40::new("se_zelda_final02"));
    }
}

unsafe extern "C" fn zelda_game_finalloop(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 24.0);
    if macros::is_excute(agent) {
        macros::ATTACK(agent, 0, 0, Hash40::new("top"), 36.0, 40, 40, 0, 120, 13.0, 0.0, -6.0, -2.0, Some(0.0), Some(-4.0), Some(38.0), 1.5, 1.0, *ATTACK_SETOFF_KIND_OFF, *ATTACK_LR_CHECK_POS, false, f32::NAN, 0.0, 0, false, false, false, false, true, *COLLISION_SITUATION_MASK_GA, *COLLISION_CATEGORY_MASK_ALL, *COLLISION_PART_MASK_ALL, false, Hash40::new("collision_attr_elec"), *ATTACK_SOUND_LEVEL_L, *COLLISION_SOUND_ATTR_ELEC, *ATTACK_REGION_NONE);
        AttackModule::set_force_reaction(agent.module_accessor, 0, true, false);
        AttackModule::set_final_finish_cut_in(agent.module_accessor, 0, true, false, -1.0, false);
    }
}

unsafe extern "C" fn zelda_effect_finalloop(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("phosphora_teleport_in"), Hash40::new("top"), 0, 0, 12, 0, 0, 0, 1.6, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn zelda_sound_finalloop(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 1.0);
    if macros::is_excute(agent) {
        macros::PLAY_STATUS(agent, Hash40::new("se_zelda_final03"));
    }
}

unsafe extern "C" fn zelda_expression_finalloop(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        ItemModule::set_have_item_visibility(agent.module_accessor, false, 0);
        ControlModule::set_rumble(agent.module_accessor, Hash40::new("rbkind_elecattack"), 0, true, *BATTLE_OBJECT_ID_INVALID as u32);
    }
}

unsafe extern "C" fn zelda_triforce_effect_failure(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 10.0);
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("phosphora_final_failure"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn zelda_triforce_effect_inhale(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("phosphora_final_inhale"), Hash40::new("triforce"), 0, 0, 0, 0, 0, 0, 1, true);
    }
}

unsafe extern "C" fn zelda_triforce_effect_seal(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        macros::EFFECT(agent, Hash40::new("phosphora_final_seal_flare"), Hash40::new("top"), 0, 0, 0, 0, 90, 0, 1, 0, 0, 0, 0, 0, 0, false);
        macros::EFFECT_FOLLOW(agent, Hash40::new("phosphora_final_seal"), Hash40::new("triforce"), 0, 0, 0, 0, 0, 0, 1, true);
        macros::EFFECT(agent, Hash40::new("phosphora_final_vanish"), Hash40::new("top"), 0, 0, 0, 0, 90, 0, 1, 0, 0, 0, 0, 0, 0, false);
        macros::EFFECT(agent, Hash40::new("phosphora_final_vanish_fragment"), Hash40::new("top"), 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, false);
    }
}

unsafe extern "C" fn zelda_triforce_effect_start(agent: &mut L2CAgentBase) {
    frame(agent.lua_state_agent, 38.0);
    if macros::is_excute(agent) {
        macros::EFFECT_FOLLOW(agent, Hash40::new("phosphora_final_impact"), Hash40::new("triforce"), 0, 0, 0, 0, 0, 0, 0.95, false);
    }
}

pub fn install() {
    Agent::new("zelda")
        .set_costume(marked_costumes())
        .status(Main, *FIGHTER_STATUS_KIND_FINAL, zelda_final_main)
        .status(Main, *FIGHTER_ZELDA_STATUS_KIND_FINAL_LOOP, zelda_finalloop_main)
        .status(End, *FIGHTER_ZELDA_STATUS_KIND_FINAL_LOOP, zelda_finalloop_end)
        .game_acmd("game_finalstart", zelda_game_finalstart, Default)
        .game_acmd("game_finalairstart", zelda_game_finalstart, Default)
        .effect_acmd("effect_finalstart", zelda_effect_finalstart, Default)
        .effect_acmd("effect_finalairstart", zelda_effect_finalstart, Default)
        .sound_acmd("sound_finalstart", zelda_sound_finalstart, Default)
        .sound_acmd("sound_finalairstart", zelda_sound_finalstart, Default)
        .game_acmd("game_finalloop", zelda_game_finalloop, Default)
        .game_acmd("game_finalairloop", zelda_game_finalloop, Default)
        .effect_acmd("effect_finalloop", zelda_effect_finalloop, Default)
        .effect_acmd("effect_finalairloop", zelda_effect_finalloop, Default)
        .sound_acmd("sound_finalloop", zelda_sound_finalloop, Default)
        .sound_acmd("sound_finalairloop", zelda_sound_finalloop, Default)
        .expression_acmd("expression_finalloop", zelda_expression_finalloop, Default)
        .expression_acmd("expression_finalairloop", zelda_expression_finalloop, Default)
        .install();
    Agent::new("zelda_triforce")
        .set_costume(marked_costumes())
        .effect_acmd("effect_failure", zelda_triforce_effect_failure, Default)
        .effect_acmd("effect_inhale", zelda_triforce_effect_inhale, Default)
        .effect_acmd("effect_seal", zelda_triforce_effect_seal, Default)
        .effect_acmd("effect_start", zelda_triforce_effect_start, Default)
        .install();

    chariot::install();
}
