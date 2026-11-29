//! The PHP library's feature tests (`tests/Feature`), ported one module per PHP test class, with
//! the same test names (in snake case), data sets and expected values, through the public API,
//! and the Rust contract the PHP tests cannot express (`api`).

mod feature {
    mod accessibility_validation;
    mod accessibility_validation_rejection;
    mod api;
    mod bulk_validation;
    mod bulk_validation_chunked;
    mod bulk_validation_performance;
    mod compliance_validation;
    mod compliance_validation_generated_id;
    mod compliance_validation_locale;
    mod consistency_validation;
    mod date_boundary_validation;
    mod date_boundary_validation_special_case;
    mod edge_case_scenario;
    mod edge_case_scenario_data_quality;
    mod naughty_strings;
    mod naughty_strings_embedded_id;
    mod real_world_validation;
    mod real_world_validation_batch;
    mod security_validation;
    mod security_validation_input_handling;
}
