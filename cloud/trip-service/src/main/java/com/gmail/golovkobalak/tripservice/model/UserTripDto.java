package com.gmail.golovkobalak.tripservice.model;

public record UserTripDto(String sessionId,
                          String date,
                          SonarDataDto startSonarData,
                          SonarDataDto endSonarData) {
}
