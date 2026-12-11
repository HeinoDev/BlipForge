local handles = {}

for i, entry in ipairs(blips) do
    local blip = AddBlipForCoord(entry.x, entry.y, entry.z)
    SetBlipSprite(blip, entry.sprite)
    SetBlipDisplay(blip, 2)
    SetBlipColour(blip, entry.color)
    SetBlipScale(blip, entry.scale)
    SetBlipAsShortRange(blip, entry.shortRange)
    BeginTextCommandSetBlipName('STRING')
    AddTextComponentSubstringPlayerName(entry.label)
    EndTextCommandSetBlipName(blip)
    handles[i] = blip
end

AddEventHandler('onClientResourceStop', function(resource)
    if resource == GetCurrentResourceName() then
        for _, blip in ipairs(handles) do
            RemoveBlip(blip)
        end
    end
end)
