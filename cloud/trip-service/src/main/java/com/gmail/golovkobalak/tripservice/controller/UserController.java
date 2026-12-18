package com.gmail.golovkobalak.tripservice.controller;

import com.gmail.golovkobalak.tripservice.model.User;
import com.gmail.golovkobalak.tripservice.model.UserLoginDto;
import com.gmail.golovkobalak.tripservice.service.AuthService;
import com.gmail.golovkobalak.tripservice.service.MongoUserDetailsService;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.security.core.annotation.AuthenticationPrincipal;
import org.springframework.web.bind.annotation.*;

import java.security.Principal;

@RestController
@RequestMapping("auth")
public class UserController {

    private final MongoUserDetailsService mongoUserDetailsService;
    private final AuthService authService;

    public UserController(MongoUserDetailsService mongoUserDetailsService, AuthService authService) {
        this.mongoUserDetailsService = mongoUserDetailsService;
        this.authService = authService;
    }

    @GetMapping("/user")
    public Principal user(@AuthenticationPrincipal Principal principal) {
        return principal;
    }

    @PostMapping("/signup")
    public ResponseEntity<Void> processSignupForm(@RequestBody User user) {
        if (user.password() == null || user.username() == null || user.email() == null) {
            return ResponseEntity.badRequest()
                    .build();
        }
        mongoUserDetailsService.save(user);

        String token = authService.generateToken(user);
        return ResponseEntity.status(HttpStatus.CREATED)
                .header("Set-Cookie", "token=" + token + "; HttpOnly; Path=/; Secure")
                .build();
    }

    @PostMapping("/login")
    public ResponseEntity<String> login(@RequestBody UserLoginDto request) {
        return authService.authenticate(request.username(), request.password())
                .map(authService::generateToken)
                .map(token -> ResponseEntity.ok()
                        .header("Set-Cookie", "token=" + token + ";  HttpOnly; Path=/; Secure")
                        .body("""
                                {"login":"success"}
                                """))
                .orElse(ResponseEntity.status(HttpStatus.UNAUTHORIZED).body("Invalid credentials"));
    }

}
