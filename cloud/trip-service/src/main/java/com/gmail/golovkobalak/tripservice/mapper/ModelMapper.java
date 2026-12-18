package com.gmail.golovkobalak.tripservice.mapper;

import com.gmail.golovkobalak.tripservice.model.SonarData;
import com.gmail.golovkobalak.tripservice.model.SonarDataDto;
import com.gmail.golovkobalak.tripservice.model.Trip;
import com.gmail.golovkobalak.tripservice.model.UserTripDto;
import org.mapstruct.Mapper;
import org.mapstruct.Mapping;
import org.mapstruct.factory.Mappers;

@Mapper
public interface ModelMapper {
    ModelMapper INSTANCE = Mappers.getMapper(ModelMapper.class);

    SonarDataDto sonarDataToSonarDataDto(SonarData sonarData);

    @Mapping(target = "tripId", source = "tripId")
    SonarData sonarDataDtoToSonarData(SonarDataDto sonarData, String tripId);

    SonarData sonarDataDtoToSonarData(SonarDataDto sonarData);

    @Mapping(target = "startSonarData", source = "startPosition")
    @Mapping(target = "endSonarData", source = "endPosition")
    UserTripDto userTripToTripDto(Trip trip);
}