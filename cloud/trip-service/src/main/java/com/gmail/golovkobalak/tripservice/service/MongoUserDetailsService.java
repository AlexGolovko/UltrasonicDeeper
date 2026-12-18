package com.gmail.golovkobalak.tripservice.service;

import com.gmail.golovkobalak.tripservice.model.User;
import com.gmail.golovkobalak.tripservice.repo.UserRepository;
import org.springframework.security.core.userdetails.UserDetails;
import org.springframework.security.core.userdetails.UserDetailsService;
import org.springframework.security.core.userdetails.UsernameNotFoundException;
import org.springframework.security.crypto.password.PasswordEncoder;
import org.springframework.stereotype.Service;

import java.util.Optional;

@Service
public class MongoUserDetailsService implements UserDetailsService {

    private final UserRepository userRepository;
    private final PasswordEncoder passwordEncoder;

    public MongoUserDetailsService(UserRepository userRepository, PasswordEncoder passwordEncoder) {
        this.userRepository = userRepository;
        this.passwordEncoder = passwordEncoder;
    }

    @Override
    public UserDetails loadUserByUsername(String username) throws UsernameNotFoundException {
        var userOptional = userRepository.findByUsername(username);
        Optional<UserDetails> userDetailsOptional = userOptional.map(user -> org.springframework.security.core.userdetails.User.builder()
                .username(user.username())
                .password(user.password())
                .authorities("ROLE_USER") // You can add roles or authorities here
                .build());
        if (userDetailsOptional.isEmpty()) {
            throw new UsernameNotFoundException("User not found with username: " + username);
        }
        // Create and return UserDetails object
        return userDetailsOptional.get();
    }

    public void save(User user) {
        Optional.of(user)
                .map(unsafeUser -> new User(null, unsafeUser.username(), passwordEncoder.encode(unsafeUser.password()), unsafeUser.email()))
                .ifPresent(userRepository::save);
    }
}