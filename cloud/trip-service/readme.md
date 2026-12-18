## Use cases

find trip by user db.trip.findAll(user.email="")  
find sonarData by trip db.sonarData.findAll(tripId="")  
find sonarData by location db.sonarData.findAll(longitude="",latitude="")

## Schema

User 1:N Trip 1:M SonarData
Collection Trip contains user  
Collection SonarData contains TripId;

## Save trip

POST http://127.0.0.1:8080/trips  
Content-Type: application/json  
UserFromSecurityContext: user

```json
{
  "sessionId": "id@mail.com123124214",
  "date": "2023-10-14",
  "sonarData": [
    {
      "depth": 10.5,
      "battery": 85.3,
      "temperature": 25.7,
      "time": "2024-02-27T12:30:45",
      "latitude": 37.7749,
      "longitude": -122.4194,
      "altitude": 10.2,
      "accuracy": 0.5,
      "tripId": 98765
    },
    {
      "depth": 10.6,
      "battery": 85.3,
      "temperature": 25.7,
      "time": "2024-02-27T12:30:45",
      "latitude": 37.7749,
      "longitude": -122.4194,
      "altitude": 10.2,
      "accuracy": 0.5,
      "tripId": 98765
    }
  ]
}
```

## Get trip by id

GET http://127.0.0.1:8080/trips?sessionId=id

```json
{
  "sessionId": "id",
  "date": "2023-10-14",
  "start_position": {
    "depth": 10.6,
    "battery": 85.3,
    "temperature": 25.7,
    "time": "2024-02-27T12:30:45",
    "latitude": 37.7749,
    "longitude": -122.4194,
    "altitude": 10.2,
    "accuracy": 0.5,
    "tripId": 98765
  },
  "end_position": {
    "depth": 10.6,
    "battery": 85.3,
    "temperature": 25.7,
    "time": "2024-02-27T12:30:45",
    "latitude": 37.7749,
    "longitude": -122.4194,
    "altitude": 10.2,
    "accuracy": 0.5,
    "tripId": 98765
  }
}
```

## Get all trips for user

Get http://127.0.0.1:8080/trips

```json
[
  {
    "sessionId": "id",
    "date": "2023-10-14",
    "start_position": {
      "depth": 10.6,
      "battery": 85.3,
      "temperature": 25.7,
      "time": "2024-02-27T12:30:45",
      "latitude": 37.7749,
      "longitude": -122.4194,
      "altitude": 10.2,
      "accuracy": 0.5,
      "tripId": 98765
    },
    "end_position": {
      "depth": 10.6,
      "battery": 85.3,
      "temperature": 25.7,
      "time": "2024-02-27T12:30:45",
      "latitude": 37.7749,
      "longitude": -122.4194,
      "altitude": 10.2,
      "accuracy": 0.5,
      "tripId": 98765
    }
  },
  {
    "sessionId": "id",
    "date": "2023-10-14",
    "start_position": {
      "depth": 10.6,
      "battery": 85.3,
      "temperature": 25.7,
      "time": "2024-02-27T12:30:45",
      "latitude": 37.7749,
      "longitude": -122.4194,
      "altitude": 10.2,
      "accuracy": 0.5,
      "tripId": 98765
    },
    "end_position": {
      "depth": 10.6,
      "battery": 85.3,
      "temperature": 25.7,
      "time": "2024-02-27T12:30:45",
      "latitude": 37.7749,
      "longitude": -122.4194,
      "altitude": 10.2,
      "accuracy": 0.5,
      "tripId": 98765
    }
  }
]

```