package com.gmail.golovkobalak.tripservice.repo;

import com.gmail.golovkobalak.tripservice.model.Trip;
import org.springframework.data.mongodb.repository.MongoRepository;
import org.springframework.stereotype.Repository;

import java.util.List;
import java.util.Optional;

@Repository
public interface TripRepository extends MongoRepository<Trip, String> {

    Optional<Trip> findBySessionId(String sessionId);

    boolean existsBySessionId(String sessionId);

    List<Trip> findByUsername(String username);
}
