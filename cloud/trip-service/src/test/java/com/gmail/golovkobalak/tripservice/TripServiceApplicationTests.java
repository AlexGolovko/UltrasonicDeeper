package com.gmail.golovkobalak.tripservice;

import com.gmail.golovkobalak.tripservice.model.Trip;
import com.gmail.golovkobalak.tripservice.model.UserTripDto;
import io.restassured.RestAssured;
import io.restassured.common.mapper.TypeRef;
import io.restassured.http.ContentType;
import io.restassured.response.Response;
import org.junit.jupiter.api.AfterEach;
import org.junit.jupiter.api.BeforeEach;
import org.junit.jupiter.api.Test;
import org.springframework.beans.factory.annotation.Autowired;
import org.springframework.boot.test.autoconfigure.web.servlet.AutoConfigureMockMvc;
import org.springframework.boot.test.context.SpringBootTest;
import org.springframework.boot.test.web.server.LocalServerPort;
import org.springframework.data.mongodb.core.MongoTemplate;
import org.springframework.test.context.ActiveProfiles;
import org.springframework.test.web.servlet.MockMvc;

import java.util.List;

import static org.junit.jupiter.api.Assertions.*;

@SpringBootTest(webEnvironment = SpringBootTest.WebEnvironment.RANDOM_PORT)
@ActiveProfiles({"dev", "common"})
@AutoConfigureMockMvc
class TripServiceApplicationTests {
    @Autowired
    MongoTemplate mongoTemplate;
    @LocalServerPort
    private int port;
    private String sessionId = "1";
    private String url = "http://localhost";
    private String username = "user";
    private String password = "pass";
    private String email = "email";
    private String token = "";
    private MockMvc mvc;

    @BeforeEach
    void setUp() {
        // Assuming authentication has been set up properly
        RestAssured.baseURI = url;
        RestAssured.port = port;
        mongoTemplate.getDb().drop();
        var user = """
                {
                  "username": "%s",
                  "password": "%s",
                  "email": "1@mail.com"
                }""".formatted(username, password);
        Response response = RestAssured.given()
                .contentType(ContentType.JSON)
                .body(user)
                .post("auth/signup");
        token = response.getCookie("token");
        assertEquals(201, response.then().extract().statusCode());
    }

    @Test
    void contextLoads() throws Exception {
    }

    @Test
    void shouldSaveTrip() throws Exception {
        String requestBody = """
                {
                  "sessionId": "id@mail.com123124214",
                  "date": "2023-10-14",
                  "sonarData": [
                    {
                      "depth": 10.2,
                      "battery": 85.3,
                      "temperature": 25.7,
                      "time": "2024-02-27T12:30:45",
                      "latitude": 37.7749,
                      "longitude": -122.4194,
                      "altitude": 10.2,
                      "accuracy": 0.5,
                      "tripId": 98765
                    },
                    {
                      "depth": 10.6,
                      "battery": 85.3,
                      "temperature": 25.7,
                      "time": "2024-02-27T12:31:45",
                      "latitude": 37.7749,
                      "longitude": -122.4194,
                      "altitude": 10.2,
                      "accuracy": 0.5,
                      "tripId": 98765
                    },{
                      "depth": 10.9,
                      "battery": 85.3,
                      "temperature": 25.7,
                      "time": "2024-02-27T12:32:45",
                      "latitude": 37.7749,
                      "longitude": -122.4194,
                      "altitude": 10.2,
                      "accuracy": 0.5,
                      "tripId": 98765
                    }
                  ]
                }
                """;

        // Make a request to a protected endpoint
        Response response = RestAssured.given()
                .contentType(ContentType.JSON)
                .cookie("token", token)
                .body(requestBody)
                .post("/trips");

        assertEquals(201, response.then()
                .extract().statusCode());
    }

    @Test
    void shouldGetAllTripsForUser() {
        Trip trip = new Trip(null, username, "1", "2023-10-14", null, null);
        mongoTemplate.save(trip);
        trip = new Trip(null, username, "2", "2023-10-15", null, null);
        mongoTemplate.save(trip);

        Response response = RestAssured.given()
                .cookie("token", token)
                .get("/trips");

        List<UserTripDto> list = response.as(new TypeRef<List<UserTripDto>>() {
        });
        assertEquals(2, list.size());
        var userTripDtoripDto = list.get(0);
        assertNotNull(userTripDtoripDto.sessionId());
    }

    @Test
    void shouldReceiveStatus401() {
        Response userResponse = RestAssured.given()
                .get("auth/user");

        assertEquals(403, userResponse.getStatusCode());
        assertTrue(userResponse.getBody().asString().isEmpty());
    }

    @AfterEach
    void cleanUp() {
        mongoTemplate.getDb().drop();
    }
}
