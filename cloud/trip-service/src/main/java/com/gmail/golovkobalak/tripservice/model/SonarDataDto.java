package com.gmail.golovkobalak.tripservice.model;

public record SonarDataDto(
        double depth,
        double battery,
        double temperature,
        String time,
        double latitude,
        double longitude,
        double altitude,
        float accuracy) {

}
