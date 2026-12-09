# Due notifications are scheduled locally on each Device

Each native Device schedules its own local notifications for the Tasks it holds, after every Sync. We chose this over a push server to stay free of a backend and of dependencies. The cost: a Device that has not Synced a new Due date stays silent until it does, and the web client has no notifications.
