package com.gmail.golovkobalak.tripservice.model;

import org.springframework.data.mongodb.core.index.Indexed;
import org.springframework.data.mongodb.core.mapping.Document;
import org.springframework.data.mongodb.core.mapping.MongoId;

@Document
public record SonarData(@MongoId String id,
                        double depth,
                        double battery,
                        double temperature,
                        String time,
                        @Indexed
                        double latitude,
                        @Indexed
                        double longitude,
                        double altitude,
                        float accuracy,
                        @Indexed
                        String tripId) {
}