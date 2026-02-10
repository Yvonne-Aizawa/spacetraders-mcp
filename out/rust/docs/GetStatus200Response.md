# GetStatus200Response

## Properties

Name | Type | Description | Notes
------------ | ------------- | ------------- | -------------
**status** | **String** | The current status of the game server. | 
**version** | **String** | The current version of the API. | 
**reset_date** | **String** | The date when the game server was last reset. | 
**description** | **String** |  | 
**stats** | [**models::GetStatus200ResponseStats**](GetStatus200ResponseStats.md) |  | 
**health** | [**models::GetStatus200ResponseHealth**](GetStatus200ResponseHealth.md) |  | 
**leaderboards** | [**models::GetStatus200ResponseLeaderboards**](GetStatus200ResponseLeaderboards.md) |  | 
**server_resets** | [**models::GetStatus200ResponseServerResets**](GetStatus200ResponseServerResets.md) |  | 
**announcements** | [**Vec<models::GetStatus200ResponseAnnouncementsInner>**](GetStatus200ResponseAnnouncementsInner.md) |  | 
**links** | [**Vec<models::GetStatus200ResponseLinksInner>**](GetStatus200ResponseLinksInner.md) |  | 

[[Back to Model list]](../README.md#documentation-for-models) [[Back to API list]](../README.md#documentation-for-api-endpoints) [[Back to README]](../README.md)


