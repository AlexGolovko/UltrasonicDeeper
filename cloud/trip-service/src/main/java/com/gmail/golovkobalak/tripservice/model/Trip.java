package com.gmail.golovkobalak.tripservice.model;

import org.springframework.data.mongodb.core.mapping.Document;
import org.springframework.data.mongodb.core.mapping.MongoId;

@Document
public record Trip(@MongoId String id,
                   String username,
                   String sessionId,
                   String date,
                   SonarData startPosition,
                   SonarData endPosition) {
}