package com.gmail.golovkobalak.tripservice.controller;

import com.gmail.golovkobalak.tripservice.model.TripDto;
import com.gmail.golovkobalak.tripservice.model.UserTripDto;
import com.gmail.golovkobalak.tripservice.service.TripService;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.security.Principal;
import java.util.List;
import java.util.Optional;

@RestController
@RequestMapping("trips")
public class TripController {

    private final TripService tripService;

    public TripController(TripService tripService) {
        this.tripService = tripService;
    }

    @PostMapping(consumes = {"application/json"}, produces = {"application/json"})
    public ResponseEntity<String> createTrip(@RequestBody TripDto tripDto, Principal principal) {
        if (tripDto.sonarData() == null) {
            return new ResponseEntity<>(HttpStatus.BAD_REQUEST);
        }
        String username = principal.getName();
        if (tripService.save(tripDto, username)) {
            return new ResponseEntity<>(HttpStatus.CREATED);
        }
        return new ResponseEntity<>(HttpStatus.BAD_REQUEST);
    }

    @GetMapping("/{sessionId}")
    public ResponseEntity<TripDto> getTrip(@PathVariable String sessionId) {
        Optional<TripDto> load = tripService.load(sessionId);
        return load.map(tripDto -> new ResponseEntity<>(tripDto, HttpStatus.OK))
                .orElseGet(() -> new ResponseEntity<>(HttpStatus.OK));
    }

    @GetMapping
    public ResponseEntity<List<UserTripDto>> getTrips(Principal principal) {
        String username = principal.getName();
        return new ResponseEntity<>(tripService.findTrips(username), HttpStatus.OK);
    }
}
