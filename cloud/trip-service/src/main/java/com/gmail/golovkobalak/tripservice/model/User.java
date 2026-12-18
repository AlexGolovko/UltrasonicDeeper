package com.gmail.golovkobalak.tripservice.model;

import org.springframework.data.mongodb.core.mapping.Document;
import org.springframework.data.mongodb.core.mapping.MongoId;

@Document
public record User(
        @MongoId
        String id,
        String username,
        String password,
        String email) {
}
