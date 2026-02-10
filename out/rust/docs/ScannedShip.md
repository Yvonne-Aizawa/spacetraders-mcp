# ScannedShip

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**symbol** | **String** | The globally unique identifier of the ship. | 
**registration** | [**models::ShipRegistration**](ShipRegistration.md) |  | 
**nav** | [**models::ShipNav**](ShipNav.md) |  | 
**frame** | Option<[**models::ScannedShipFrame**](ScannedShipFrame.md)> |  | [optional]
**reactor** | Option<[**models::ScannedShipReactor**](ScannedShipReactor.md)> |  | [optional]
**engine** | [**models::ScannedShipEngine**](ScannedShipEngine.md) |  | 
**mounts** | Option<[**Vec<models::ScannedShipMountsInner>**](ScannedShipMountsInner.md)> | List of mounts installed in the ship. | [optional]

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


