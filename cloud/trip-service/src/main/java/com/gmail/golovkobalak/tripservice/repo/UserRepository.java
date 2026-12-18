package com.gmail.golovkobalak.tripservice.repo;

import com.gmail.golovkobalak.tripservice.model.User;
import org.springframework.data.mongodb.repository.MongoRepository;

import java.util.Optional;

public interface UserRepository extends MongoRepository<User, String> {

    Optional<User> findByUsername(String username);
}
