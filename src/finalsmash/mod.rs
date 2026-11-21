use super::*;

unsafe extern "C" fn zelda_effect_finalstart(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        EffectModule::req_screen(agent.module_accessor, Hash40::new("bg_zelda_final"), false, false, false);
        macros::EFFECT_FOLLOW(agent, Hash40::new("phosphora_final_flash"), Hash40::new("havel"), 0, 0, 0.5, 0, 0, 0, 1.3, true);
    }
}

unsafe extern "C" fn zelda_effect_finalairstart(agent: &mut L2CAgentBase) {
    if macros::is_excute(agent) {
        EffectModule::req_screen(agent.module_accessor, Hash40::new("bg_zelda_final"), false, false, false);
        macros::EFFECT_FOLLOW(agent, Hash40::new("phosphora_final_flash"), Hash40::new("havel"), 0, 0, 0.5, 0, 0, 0, 1.3, true);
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
        .effect_acmd("effect_finalstart", zelda_effect_finalstart, Default)
        .effect_acmd("effect_finalairstart", zelda_effect_finalairstart, Default)
        .install();
    Agent::new("zelda_triforce")
        .set_costume(marked_costumes())
        .effect_acmd("effect_failure", zelda_triforce_effect_failure, Default)
        .effect_acmd("effect_inhale", zelda_triforce_effect_inhale, Default)
        .effect_acmd("effect_seal", zelda_triforce_effect_seal, Default)
        .effect_acmd("effect_start", zelda_triforce_effect_start, Default)
        .install();
}
