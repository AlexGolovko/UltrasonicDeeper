package com.gmail.golovkobalak.tripservice.service;

import com.gmail.golovkobalak.tripservice.model.User;
import com.gmail.golovkobalak.tripservice.repo.UserRepository;
import io.jsonwebtoken.Jwts;
import org.springframework.security.crypto.password.PasswordEncoder;
import org.springframework.stereotype.Component;

import javax.crypto.SecretKey;
import java.util.Date;
import java.util.List;
import java.util.Optional;

@Component
public class AuthService {

    private final UserRepository userRepository;
    private final PasswordEncoder passwordEncoder;
    private final SecretKey jwtSecretKey;

    public AuthService(UserRepository userRepository, PasswordEncoder passwordEncoder, SecretKey jwtSecretKey) {
        this.userRepository = userRepository;
        this.passwordEncoder = passwordEncoder;
        this.jwtSecretKey = jwtSecretKey;
    }

    public Optional<User> authenticate(String username, String password) {
        return userRepository.findByUsername(username)
                .filter(user -> passwordEncoder.matches(password, user.password()))
                .map(user -> new User(null, user.username(), null, user.email()));
    }

    public String generateToken(User user) {
        return Jwts.builder()
                .subject(user.username())
                .expiration(generateExpirationDate())
                .claim("roles", List.of("USER"))
                .signWith(jwtSecretKey).compact();
    }

    // Utility method to set token expiration (e.g., 1 hour)
    private Date generateExpirationDate() {
        return new Date(System.currentTimeMillis() + 3600000); // 1 hour in milliseconds
    }
}
