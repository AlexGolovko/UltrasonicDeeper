package com.gmail.golovkobalak.tripservice.model;

import java.util.List;

public record TripDto(String sessionId, String date, List<SonarDataDto> sonarData) {
}
