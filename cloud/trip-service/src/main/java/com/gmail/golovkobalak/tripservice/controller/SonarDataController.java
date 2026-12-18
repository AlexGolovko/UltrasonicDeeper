package com.gmail.golovkobalak.tripservice.controller;

import com.gmail.golovkobalak.tripservice.model.SonarDataDto;
import com.gmail.golovkobalak.tripservice.service.SonarDataService;
import org.springframework.http.HttpStatus;
import org.springframework.http.ResponseEntity;
import org.springframework.web.bind.annotation.*;

import java.util.List;

@RestController
@RequestMapping("sonardatas")
public class SonarDataController {

    private final SonarDataService service;

    public SonarDataController(SonarDataService service) {
        this.service = service;
    }

    @GetMapping(produces = {"application/json"})
    public ResponseEntity<List<SonarDataDto>> getSonarData(@RequestParam String north, @RequestParam String east, @RequestParam String south, @RequestParam String west) {
        return new ResponseEntity<>(service.getSonarData(north, east, south, west), HttpStatus.OK);
    }

    @GetMapping(value = "/trip/{tripId}", produces = {"application/json"})
    public ResponseEntity<List<SonarDataDto>> getSonarDataByTripId(@PathVariable String tripId) {
        return new ResponseEntity<>(service.getSonarDataByTripId(tripId), HttpStatus.OK);
    }
}
