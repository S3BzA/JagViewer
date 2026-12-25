//! What bolts to, drives or feeds what. Names that come in left/right pairs are written
//! without their side and join like to like.

use crate::model::{Car, Kind::*};

#[rustfmt::skip]
pub fn add(car: &mut Car) {
    // Body shell
    car.link(Fixed, &[
        ("bonnet", "scuttle"), ("bonnet", "radiator_panel"), ("scuttle", "bulkhead"), ("scuttle", "scuttle_vent"), ("scuttle", "a_post"),
        ("front_wing", "inner_wing"), ("front_wing", "front_valance"), ("front_wing", "a_post"), ("front_wing", "sill"), ("front_wing", "radiator_panel"),
        ("front_door", "a_post"), ("rear_door", "b_post"), ("rear_wing", "rear_arch"), ("rear_wing", "tail_panel"), ("rear_wing", "rear_quarter"),
        ("rear_wing", "tonneau_panel"), ("rear_spat", "rear_wing"), ("boot_lid", "tonneau_panel"), ("roof", "a_post"), ("roof", "b_post"), ("roof", "rear_quarter"),
        ("b_post", "sill"), ("a_post", "sill"), ("floor", "sill"), ("floor", "tunnel"), ("floor", "bulkhead"), ("floor", "chassis_rail"), ("floor", "seat_pan"),
        ("tunnel", "gearbox_dome"), ("inner_wing", "bulkhead"), ("inner_wing", "chassis_rail"), ("inner_wing", "radiator_panel"), ("front_arch", "inner_wing"),
        ("rear_arch", "boot_floor"), ("rear_arch", "chassis_rail"), ("seat_pan", "boot_floor"), ("boot_floor", "spare_well"), ("boot_floor", "chassis_rail"),
        ("boot_floor", "tail_panel"), ("fuel_flap", "rear_wing_lh"),
    ]);
    // Glass, brightwork, cabin
    car.link(Fixed, &[
        ("windscreen", "windscreen_seal"), ("windscreen_seal", "a_post"), ("windscreen_seal", "scuttle"), ("rear_window", "rear_quarter"), ("rear_window", "roof"),
        ("front_quarterlight", "front_door"), ("front_door_glass", "front_door"), ("rear_door_glass", "rear_door"),
        ("grille", "radiator_panel"), ("grille", "grille_badge"), ("grille", "front_valance"), ("mascot", "bonnet"), ("front_bumper", "chassis_rail"), ("rear_bumper", "chassis_rail"),
        ("front_overrider", "front_bumper"), ("rear_overrider", "rear_bumper"), ("front_door_handle", "front_door"), ("rear_door_handle", "rear_door"),
        ("waist_moulding", "front_door"), ("waist_moulding", "rear_door"), ("boot_plinth", "boot_lid"), ("dash_top", "scuttle"), ("centre_facia", "instrument_panel"),
        ("instrument_panel", "scuttle"), ("facia_right", "instrument_panel"), ("facia_left", "instrument_panel"), ("dash_casing", "facia_right"), ("dash_casing", "facia_left"),
        ("heater_console", "tunnel"), ("front_seat", "seat_runner"), ("seat_runner", "floor"), ("rear_cushion", "seat_pan"), ("rear_squab", "seat_pan"),
        ("front_trim", "front_door"), ("rear_trim", "rear_door"), ("front_winder", "front_door"), ("rear_winder", "rear_door"), ("front_lock", "front_door"), ("rear_lock", "rear_door"),
        ("mirror", "roof"), ("carpets", "floor"), ("carpets", "gearbox_dome"),
    ]);
    car.link(Control, &[
        ("front_winder", "front_door_glass"), ("rear_winder", "rear_door_glass"), ("front_door_handle", "front_lock"), ("rear_door_handle", "rear_lock"),
        ("front_lock", "b_post"),
    ]);
    // Engine
    car.link(Fixed, &[
        ("crankshaft", "main_bearings"), ("main_bearings", "block"), ("crankshaft", "flywheel"), ("crankshaft", "damper"), ("damper", "crank_pulley"), ("crankshaft", "crank_sprocket"),
        ("head", "head_gasket"), ("head_gasket", "block"), ("inlet_cover", "head"), ("exhaust_cover", "head"), ("inlet_cam", "head"), ("exhaust_cam", "head"),
        ("inlet_valves", "head"), ("exhaust_valves", "head"), ("inlet_manifold", "head"), ("exhaust_manifold_front", "head"), ("exhaust_manifold_rear", "head"),
        ("breather", "head"), ("oil_filler", "exhaust_cover"), ("spark_plugs", "head"), ("timing_cover", "block"), ("intermediate_sprockets", "block"),
        ("cam_sprocket_rh", "inlet_cam"), ("cam_sprocket_lh", "exhaust_cam"), ("idler_sprocket", "head"), ("chain_tensioner", "block"), ("chain_dampers", "block"),
        ("sump", "block"), ("sump_filter", "sump"), ("oil_pump", "block"), ("oil_filter", "block"), ("dipstick", "block"),
        ("engine_mount", "block"), ("engine_mount", "crossmember"), ("rear_mount", "gearbox"), ("rear_mount", "floor"), ("stabiliser", "bellhousing"), ("stabiliser", "bulkhead"),
        ("dynamo", "dynamo_bracket"), ("dynamo_bracket", "block"), ("starter", "bellhousing"), ("distributor", "block"),
    ]);
    car.link(Drive, &[
        ("pistons", "con_rods"), ("con_rods", "crankshaft"), ("crank_sprocket", "bottom_chain"), ("bottom_chain", "intermediate_sprockets"), ("intermediate_sprockets", "top_chain"),
        ("top_chain", "cam_sprocket_rh"), ("top_chain", "cam_sprocket_lh"), ("top_chain", "idler_sprocket"), ("bottom_chain", "chain_tensioner"), ("chain_dampers", "top_chain"), ("chain_dampers", "bottom_chain"),
        ("inlet_cam", "inlet_valves"), ("exhaust_cam", "exhaust_valves"), ("crankshaft", "oil_pump_drive"), ("oil_pump_drive", "oil_pump"), ("oil_pump_drive", "distributor"),
        ("crank_pulley", "fan_belt"), ("fan_belt", "fan_pulley"), ("fan_belt", "dynamo"), ("fan_pulley", "water_pump"), ("fan_pulley", "fan"), ("starter", "flywheel"),
        ("inlet_cam", "rev_drive"), ("rev_drive", "rev_counter"),
    ]);
    car.link(Oil, &[
        ("sump_filter", "oil_pipes"), ("oil_pipes", "oil_pump"), ("oil_pipes", "block"), ("oil_filter", "oil_gauge_pipe"), ("oil_gauge_pipe", "oil_water_gauge"),
        ("block", "cam_oil_pipe"), ("cam_oil_pipe", "inlet_cam"), ("cam_oil_pipe", "exhaust_cam"), ("chain_tensioner", "block"),
    ]);
    // Cooling
    car.link(Fixed, &[
        ("radiator", "radiator_panel"), ("fan_cowl", "radiator"), ("radiator_cap", "radiator"), ("water_pump", "timing_cover"), ("radiator_drain", "radiator"), ("block_drain", "block"),
        ("heater", "bulkhead"), ("heater_motor", "heater"), ("heater_tap", "heater"), ("water_rail", "head"), ("thermostat", "water_rail"), ("choke_thermostat", "water_rail"),
    ]);
    car.link(Coolant, &[
        ("radiator", "bottom_hose"), ("bottom_hose", "water_pump"), ("water_pump", "block"), ("block", "head"), ("head", "water_rail"), ("thermostat", "top_hose"), ("top_hose", "radiator"),
        ("thermostat", "bypass_hose"), ("bypass_hose", "water_pump"), ("water_rail", "heater_hoses"), ("heater_hoses", "heater_tap"), ("heater_hoses", "heater"), ("heater_hoses", "water_pump"),
        ("inlet_manifold", "water_rail"), ("temp_capillary", "inlet_manifold"),
    ]);
    car.link(Control, &[("temp_capillary", "oil_water_gauge")]);
    car.link(Gas, &[("heater", "demister_ducts"), ("demister_ducts", "windscreen"), ("breather", "breather_pipe"), ("breather_pipe", "intake_pipe")]);
    // Fuel and air
    car.link(Fixed, &[
        ("carb_front", "inlet_manifold"), ("carb_rear", "inlet_manifold"), ("float_chambers", "carb_front"), ("float_chambers", "carb_rear"), ("aux_carb", "carb_front"),
        ("fuel_tank", "boot_floor"), ("tank_filter", "fuel_tank"), ("fuel_filler", "fuel_flap"), ("tank_unit", "fuel_tank"), ("fuel_filter", "inner_wing_rh"), ("air_cleaner", "exhaust_cover"), ("fuel_pump", "rear_wing_lh"),
    ]);
    car.link(Fuel, &[
        ("fuel_filler", "fuel_tank"), ("fuel_tank", "fuel_flex"), ("fuel_flex", "fuel_pump"), ("fuel_flex", "fuel_pipe_main"), ("fuel_pipe_main", "fuel_filter"),
        ("fuel_filter", "fuel_pipe_carbs"), ("fuel_pipe_carbs", "float_chambers"), ("aux_carb", "starting_pipes"), ("starting_pipes", "inlet_manifold"),
    ]);
    car.link(Gas, &[
        ("air_cleaner", "intake_pipe"), ("intake_pipe", "carb_front"), ("intake_pipe", "carb_rear"), ("exhaust_manifold_front", "downpipe_front"), ("exhaust_manifold_rear", "downpipe_rear"),
        ("downpipe_front", "silencer_inner"), ("downpipe_rear", "silencer_outer"), ("silencer_inner", "tail_pipes"), ("silencer_outer", "tail_pipes"),
    ]);
    car.link(Fixed, &[("exhaust_mounts", "silencer_inner"), ("exhaust_mounts", "silencer_outer"), ("exhaust_mounts", "tail_pipes"), ("exhaust_mounts", "floor")]);
    car.link(Control, &[("accelerator", "throttle_linkage"), ("throttle_linkage", "carb_front"), ("throttle_linkage", "carb_rear")]);
    // Transmission
    car.link(Fixed, &[
        ("bellhousing", "block"), ("bellhousing", "gearbox"), ("clutch_cover", "flywheel"), ("clutch_slave", "bellhousing"), ("gearbox_cover", "gearbox"), ("overdrive", "gearbox"),
        ("overdrive_solenoid", "overdrive"), ("reverse_switch", "gearbox_cover"), ("top_gear_switch", "gearbox_cover"), ("half_shaft", "rear_hub"), ("gearbox_dome", "gearbox"),
    ]);
    car.link(Drive, &[
        ("flywheel", "clutch_plate"), ("clutch_plate", "clutch_cover"), ("clutch_plate", "gearbox"), ("release_bearing", "clutch_cover"), ("overdrive", "uj_front"), ("uj_front", "propshaft"),
        ("propshaft", "uj_rear"), ("uj_rear", "pinion_flange"), ("pinion_flange", "crownwheel"), ("crownwheel", "diff"), ("crownwheel", "half_shaft"), ("rear_hub", "rear_wheel"), ("overdrive", "speedo_cable"), ("speedo_cable", "speedometer"),
    ]);
    car.link(Control, &[("gear_lever", "gearbox_cover"), ("clutch_slave", "release_bearing"), ("clutch_pedal", "clutch_master")]);
    car.link(Hydraulic, &[("clutch_master", "clutch_hose"), ("clutch_hose", "clutch_slave")]);
    // Suspension
    car.link(Fixed, &[
        ("crossmember", "subframe_mount"), ("subframe_mount", "chassis_rail"), ("upper_wishbone", "crossmember"), ("lower_wishbone", "crossmember"), ("front_spring", "crossmember"), ("front_spring", "spring_pan"),
        ("spring_pan", "lower_wishbone"), ("front_damper", "spring_pan"), ("front_damper", "crossmember"), ("upper_wishbone", "upper_ball_joint"), ("lower_wishbone", "lower_ball_joint"),
        ("upper_ball_joint", "stub_axle_carrier"), ("lower_ball_joint", "stub_axle_carrier"), ("front_hub", "stub_axle_carrier"), ("anti_roll_bar", "anti_roll_link"), ("anti_roll_link", "lower_wishbone"), ("anti_roll_link", "chassis_rail"),
        ("rear_spring", "diff"), ("rear_spring", "spring_clamp"), ("spring_clamp", "chassis_rail"), ("rear_spring", "spring_front_pad"), ("spring_front_pad", "chassis_rail"),
        ("rear_damper", "diff"), ("rear_damper", "boot_floor"), ("torque_arm", "diff"), ("torque_arm", "seat_pan"), ("panhard_rod", "diff"), ("panhard_rod", "chassis_rail_rh"),
    ]);
    // Steering
    car.link(Control, &[
        ("steering_wheel", "upper_column"), ("upper_column", "lower_column"), ("lower_column", "steering_box"), ("steering_box", "drop_arm"), ("drop_arm", "track_rod"), ("track_rod", "idler_lever"),
        ("idler_lever", "idler"), ("tie_rod_rh", "drop_arm"), ("tie_rod_lh", "idler_lever"), ("tie_rod", "steering_arm"),
    ]);
    car.link(Fixed, &[("steering_arm", "stub_axle_carrier"), ("steering_box", "crossmember"), ("idler", "crossmember"), ("upper_column", "instrument_panel")]);
    // Brakes
    car.link(Control, &[
        ("brake_pedal", "brake_master"), ("handbrake_lever", "handbrake_shaft"), ("handbrake_shaft", "handbrake_cable"), ("handbrake_cable", "handbrake_compensator"), ("handbrake_compensator", "handbrake_caliper"),
    ]);
    car.link(Hydraulic, &[
        ("brake_master", "brake_pipe_master"), ("brake_pipe_master", "servo"), ("servo", "brake_pipe_front"), ("brake_pipe_front", "front_brake_hose"), ("front_brake_hose", "front_caliper"),
        ("brake_pipe_front", "brake_pipe_rear"), ("brake_pipe_rear", "rear_brake_hose"), ("rear_brake_hose", "brake_pipe_axle"), ("brake_pipe_axle", "rear_caliper"), ("stop_switch", "brake_pipe_front"),
    ]);
    car.link(Vacuum, &[("inlet_manifold", "vacuum_pipe"), ("vacuum_pipe", "vacuum_tank"), ("vacuum_pipe", "servo")]);
    car.link(Gas, &[("servo_air_cleaner", "servo")]);
    car.link(Fixed, &[
        ("front_disc", "front_hub"), ("rear_disc", "rear_hub"), ("front_caliper", "stub_axle_carrier"), ("rear_caliper", "diff"), ("front_pads", "front_caliper"), ("rear_pads", "rear_caliper"),
        ("handbrake_caliper", "rear_caliper"), ("handbrake_lever", "floor"), ("handbrake_compensator", "diff"), ("pedal_box", "bulkhead"), ("pedal_box", "brake_pedal"), ("pedal_box", "clutch_pedal"), ("pedal_box", "brake_master"), ("pedal_box", "clutch_master"),
        ("servo", "inner_wing_rh"), ("vacuum_tank", "front_arch_rh"), ("servo_air_cleaner", "inner_wing_rh"), ("accelerator", "bulkhead"),
    ]);
    // Wheels
    car.link(Fixed, &[("front_tyre", "front_wheel"), ("rear_tyre", "rear_wheel"), ("front_spinner", "front_hub"), ("rear_spinner", "rear_hub"), ("spare_wheel", "spare_well")]);
    car.link(Drive, &[("front_wheel", "front_hub"), ("front_wheel", "front_spinner"), ("rear_wheel", "rear_spinner")]);
    // Electrical units: what they are mounted on
    car.link(Fixed, &[
        ("battery", "battery_tray"), ("battery_tray", "bulkhead"), ("solenoid", "bulkhead"), ("control_box", "inner_wing_lh"), ("fuse_box", "inner_wing_lh"), ("coil", "plug_leads"), ("distributor", "plug_leads"), ("plug_leads", "spark_plugs"),
        ("speedometer", "instrument_panel"), ("rev_counter", "instrument_panel"), ("clock", "rev_counter"), ("ammeter", "instrument_panel"), ("fuel_gauge", "instrument_panel"), ("oil_water_gauge", "instrument_panel"),
        ("lighting_switch", "instrument_panel"), ("ignition_switch", "instrument_panel"), ("cigar_lighter", "instrument_panel"), ("starter_push", "instrument_panel"), ("wiper_switch", "instrument_panel"), ("panel_switch", "instrument_panel"),
        ("heater_switch", "instrument_panel"), ("interior_switch", "instrument_panel"), ("ignition_light", "speedometer"), ("main_beam_light", "speedometer"), ("reserve_light", "fuel_gauge"),
        ("panel_lights", "speedometer"), ("panel_lights", "rev_counter"), ("overdrive_switch", "facia_right"), ("horn_push", "steering_wheel"), ("flasher_switch", "upper_column"), ("flasher_light", "flasher_switch"), ("dip_switch", "floor"),
        ("headlamp", "front_wing"), ("sidelamp", "front_wing"), ("front_flasher", "front_wing"), ("fog_lamp", "front_valance"), ("tail_lamp", "rear_wing"), ("reverse_lamp", "boot_plinth"), ("number_lamp", "boot_plinth"),
        ("interior_lights", "b_post"), ("interior_lights", "rear_quarter"), ("horn", "radiator_panel"), ("flasher_unit", "dash_top"), ("wiper_motor", "inner_wing_rh"), ("wheelbox", "scuttle"), ("wheelbox_rh", "facia_right"), ("wheelbox_lh", "facia_left"), ("washer_bottle", "inner_wing_rh"),
        ("courtesy_switch", "a_post"), ("overdrive_relay", "bulkhead"),
    ]);
    car.link(Drive, &[("wiper_motor", "wiper_rack"), ("wiper_rack", "wheelbox"), ("wheelbox", "wiper_arm")]);
}
