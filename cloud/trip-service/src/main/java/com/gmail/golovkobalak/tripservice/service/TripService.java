package com.gmail.golovkobalak.tripservice.service;

import com.gmail.golovkobalak.tripservice.mapper.ModelMapper;
import com.gmail.golovkobalak.tripservice.model.SonarDataDto;
import com.gmail.golovkobalak.tripservice.model.Trip;
import com.gmail.golovkobalak.tripservice.model.TripDto;
import com.gmail.golovkobalak.tripservice.model.UserTripDto;
import com.gmail.golovkobalak.tripservice.repo.TripRepository;
import org.slf4j.Logger;
import org.slf4j.LoggerFactory;
import org.springframework.stereotype.Service;

import java.util.List;
import java.util.Optional;

@Service
public class TripService {

    private final TripRepository tripRepository;
    private final SonarDataService sonarDataService;
    Logger logger = LoggerFactory.getLogger(TripService.class);

    public TripService(TripRepository tripRepository, SonarDataService sonarDataService) {
        this.tripRepository = tripRepository;
        this.sonarDataService = sonarDataService;
    }


    public boolean save(TripDto tripDto, String username) {
        if (tripRepository.existsBySessionId(tripDto.sessionId())) {
            return false;
        }
        List<SonarDataDto> sonarDataDtos = tripDto.sonarData();
        var first = ModelMapper.INSTANCE.sonarDataDtoToSonarData(sonarDataDtos.getFirst());
        var last = ModelMapper.INSTANCE.sonarDataDtoToSonarData(sonarDataDtos.getLast());
        Trip trip = new Trip(null, username, tripDto.sessionId(), tripDto.date(), first, last);
        Trip savedTrip = tripRepository.save(trip);
        sonarDataService.saveSonarData(sonarDataDtos, savedTrip.id());
        return true;
    }


    public Optional<TripDto> load(String sessionId) {
        var tripOptional = tripRepository.findBySessionId(sessionId);
        if (tripOptional.isEmpty())
            return Optional.empty();
        Trip trip = tripOptional.get();
        List<SonarDataDto> sonarDataDtos = sonarDataService.getSonarDataByTripId(trip.id());
        return Optional.of(new TripDto(trip.sessionId(), trip.date(), sonarDataDtos));
    }

    public List<UserTripDto> findTrips(String username) {
        return tripRepository.findByUsername(username).stream()
                .map(ModelMapper.INSTANCE::userTripToTripDto)
                .toList();
    }

}
