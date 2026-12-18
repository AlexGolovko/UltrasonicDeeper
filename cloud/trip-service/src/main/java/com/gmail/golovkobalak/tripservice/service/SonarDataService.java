package com.gmail.golovkobalak.tripservice.service;

import com.gmail.golovkobalak.tripservice.mapper.ModelMapper;
import com.gmail.golovkobalak.tripservice.model.SonarData;
import com.gmail.golovkobalak.tripservice.model.SonarDataDto;
import com.gmail.golovkobalak.tripservice.repo.SonarDataRepository;
import org.springframework.stereotype.Component;

import java.util.List;
import java.util.Optional;

@Component
public class SonarDataService {
    private final SonarDataRepository sonarDataRepository;

    public SonarDataService(SonarDataRepository sonarDataRepository) {
        this.sonarDataRepository = sonarDataRepository;
    }


    public List<SonarDataDto> getSonarData(String north, String east, String south, String west) {
        double northd = Double.parseDouble(north);
        double eastd = Double.parseDouble(east);
        double southd = Double.parseDouble(south);
        double westd = Double.parseDouble(west);
        return sonarDataRepository.findByBox(southd, northd, westd, eastd)
                .stream().map(ModelMapper.INSTANCE::sonarDataToSonarDataDto).toList();
    }

    public void saveSonarData(List<SonarDataDto> sonarDataDtos, String tripId) {
        List<SonarData> sonarDatas = Optional.ofNullable(sonarDataDtos)
                .orElse(List.of())
                .stream()
                .parallel()
                .map(sn -> ModelMapper.INSTANCE.sonarDataDtoToSonarData(sn, tripId))
                .toList();
        sonarDataRepository.saveAll(sonarDatas);
    }

    public List<SonarDataDto> getSonarDataByTripId(String tripId) {
        return sonarDataRepository.findByTripId(tripId)
                .stream()
                .map(ModelMapper.INSTANCE::sonarDataToSonarDataDto)
                .toList();
    }
}
