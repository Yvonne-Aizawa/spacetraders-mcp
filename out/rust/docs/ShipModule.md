# ShipModule

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**symbol** | **Symbol** | The symbol of the module. (enum: MODULE_MINERAL_PROCESSOR_I, MODULE_GAS_PROCESSOR_I, MODULE_CARGO_HOLD_I, MODULE_CARGO_HOLD_II, MODULE_CARGO_HOLD_III, MODULE_CREW_QUARTERS_I, MODULE_ENVOY_QUARTERS_I, MODULE_PASSENGER_CABIN_I, MODULE_MICRO_REFINERY_I, MODULE_ORE_REFINERY_I, MODULE_FUEL_REFINERY_I, MODULE_SCIENCE_LAB_I, MODULE_JUMP_DRIVE_I, MODULE_JUMP_DRIVE_II, MODULE_JUMP_DRIVE_III, MODULE_WARP_DRIVE_I, MODULE_WARP_DRIVE_II, MODULE_WARP_DRIVE_III, MODULE_SHIELD_GENERATOR_I, MODULE_SHIELD_GENERATOR_II) | 
**name** | **String** | Name of this module. | 
**description** | **String** | Description of this module. | 
**capacity** | Option<**i32**> | Modules that provide capacity, such as cargo hold or crew quarters will show this value to denote how much of a bonus the module grants. | [optional]
**range** | Option<**i32**> | Modules that have a range will such as a sensor array show this value to denote how far can the module reach with its capabilities. | [optional]
**requirements** | [**models::ShipRequirements**](ShipRequirements.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


